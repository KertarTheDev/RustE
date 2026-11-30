//! Real PTY lifecycle contract; no model, journal or photo filesystem access.
#[cfg(unix)]
fn main() -> local_agent_terminal::Result<()> {
    use local_agent_terminal::{
        Terminal, View,
        editor::{Input, Key},
    };
    use rustix::fs::fcntl_getfl;
    use rustix::termios::{self, Termios};
    use std::{io, process::Command};
    struct Contract {
        original: Termios,
        mode: String,
        flags: rustix::fs::OFlags,
        ticks: usize,
        done: bool,
    }
    impl View for Contract {
        fn mouse_tracking(&self) -> local_agent_terminal::MouseTracking {
            if self.mode == "mouse-toggle" {
                match self.ticks {
                    2 => local_agent_terminal::MouseTracking::Disabled,
                    3 => local_agent_terminal::MouseTracking::ButtonMotion,
                    _ => local_agent_terminal::MouseTracking::AllMotion,
                }
            } else if self.mode == "mouse-button" {
                local_agent_terminal::MouseTracking::ButtonMotion
            } else if self.mode.starts_with("mouse-") {
                local_agent_terminal::MouseTracking::AllMotion
            } else {
                local_agent_terminal::MouseTracking::Disabled
            }
        }
        fn working(&self) -> bool {
            false
        }
        fn clear_editor(&mut self) {}
        fn cancel(&mut self) {}
        fn disconnect(&mut self) {}
        fn updates(&mut self) -> local_agent_terminal::Result<bool> {
            self.ticks += 1;
            if self.mode == "update-error" || (self.mode == "mouse-update-error" && self.ticks > 1)
            {
                local_agent_terminal::fail("UPDATE_FAILURE")
            } else {
                Ok(false)
            }
        }
        fn finished(&self) -> bool {
            if self.mode == "mouse-suspend" || self.mode.contains("resume-") {
                self.done
            } else if self.mode == "mouse-toggle" {
                self.ticks >= 5
            } else if self.mode.starts_with("mouse-") {
                self.ticks >= 3
            } else {
                true
            }
        }
        fn finish(&mut self) -> local_agent_terminal::Result<()> {
            if matches!(
                self.mode.as_str(),
                "finish-error" | "both-errors" | "mouse-finish-error"
            ) {
                local_agent_terminal::fail("FINISH_FAILURE")
            } else {
                Ok(())
            }
        }
        fn after_restore(
            &mut self,
            terminal: &Terminal,
            _: (usize, usize),
        ) -> local_agent_terminal::Result<()> {
            let restored = termios::tcgetattr(io::stdin())?;
            assert_eq!(restored.input_modes, self.original.input_modes);
            assert_eq!(restored.output_modes, self.original.output_modes);
            assert_eq!(restored.control_modes, self.original.control_modes);
            assert_eq!(restored.local_modes, self.original.local_modes);
            assert_eq!(
                format!("{:?}", restored.special_codes),
                format!("{:?}", self.original.special_codes)
            );
            #[cfg(target_os = "linux")]
            assert_eq!(restored.line_discipline, self.original.line_discipline);
            assert_eq!(restored.input_speed(), self.original.input_speed());
            assert_eq!(restored.output_speed(), self.original.output_speed());
            terminal.write_restored(b"AFTER_RESTORE_OK\n")?;
            let result = if matches!(self.mode.as_str(), "signal-after" | "stalled-output") {
                terminal.write_restored(&vec![b'X'; 4 * 1024 * 1024])
            } else {
                terminal.write_restored(b"EXIT_BYTES_OK\n")
            };
            assert_eq!(fcntl_getfl(io::stdout())?, self.flags);
            result?;
            if matches!(
                self.mode.as_str(),
                "output-error" | "both-errors" | "mouse-output-error"
            ) {
                local_agent_terminal::fail("OUTPUT_FAILURE")
            } else {
                Ok(())
            }
        }
        fn quitting(&self) -> bool {
            true
        }
        fn key(
            &mut self,
            key: Key,
            terminal: &mut Terminal,
            _: &mut Input,
        ) -> local_agent_terminal::Result<()> {
            if self.mode.contains("resume-") && key == Key::Enter {
                use std::io::Write;
                if self.mode.ends_with("resume-repeat") {
                    terminal.resume()?;
                    terminal.resume()?;
                    terminal.suspend()?;
                    terminal.suspend()?;
                } else {
                    use std::os::{fd::AsFd, unix::net::UnixStream};
                    terminal.suspend()?;
                    let output = io::stdout().as_fd().try_clone_to_owned()?;
                    let (broken, peer) = UnixStream::pair()?;
                    drop(peer);
                    rustix::stdio::dup2_stdout(&broken)?;
                    let result = terminal.resume();
                    let restored = termios::tcgetattr(io::stdin())?;
                    rustix::stdio::dup2_stdout(&output)?;
                    io::stdout().flush()?;
                    assert!(result.is_err(), "Disconnected output must fail resume");
                    assert_eq!(
                        restored.local_modes, self.original.local_modes,
                        "Failed resume must restore cooked input before returning"
                    );
                    println!("FAILED_RESUME_ROLLED_BACK");
                }
                terminal.resume()?;
                terminal.resume()?;
                self.done = true;
            }
            if self.mode == "mouse-suspend" && key == Key::Enter {
                use std::io::Write;
                terminal.suspend()?;
                assert_eq!(
                    termios::tcgetattr(io::stdin())?.local_modes,
                    self.original.local_modes
                );
                println!("MOUSE_SUSPENDED");
                std::io::stdout().flush()?;
                terminal.resume()?;
                self.done = true;
            }
            Ok(())
        }
        fn error(&mut self, _: &(dyn std::error::Error + Send + Sync)) {}
        fn take_discard_keys(&mut self) -> bool {
            false
        }
        fn frame(&self, _: (usize, usize)) -> String {
            if self.mode.contains("resume-") {
                "RESUME_READY".into()
            } else if self.mode.starts_with("mouse-") {
                "MOUSE_READY".into()
            } else {
                String::new()
            }
        }
    }
    if let Ok(mode) = std::env::var("LOCAL_AGENT_TTY_CONTRACT_MODE") {
        let original = termios::tcgetattr(io::stdin())?;
        let flags = fcntl_getfl(io::stdout())?;
        return local_agent_terminal::run(|| {
            if mode == "initialize-error" {
                local_agent_terminal::fail("INIT_FAILURE")
            } else {
                Ok(Contract {
                    original,
                    mode,
                    flags,
                    ticks: 0,
                    done: false,
                })
            }
        });
    }
    let result = Command::new("python3")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/restore_contract.py"
        ))
        .arg(std::env::current_exe()?)
        .args(
            std::env::args()
                .skip(1)
                .filter_map(|arg| arg.strip_prefix("--mode=").map(str::to_owned)),
        )
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LC_ALL", "C.UTF-8")
        .output()?;
    print!("{}", String::from_utf8_lossy(&result.stdout));
    if !result.status.success() {
        return local_agent_terminal::fail(String::from_utf8_lossy(&result.stderr).into_owned());
    }
    Ok(())
}
#[cfg(not(unix))]
fn main() {
    panic!("The real terminal restoration contract requires Unix");
}
