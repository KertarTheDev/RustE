//! Continuing-host signal ownership through real private terminal lifecycles.
#[cfg(unix)]
fn main() -> local_agent_terminal::Result<()> {
    use local_agent_terminal::{
        SignalPolicy, Terminal, TerminalRequired, View,
        editor::{Input, Key},
    };
    use rustix::{fs::fcntl_getfl, termios};
    use std::{
        io::{self, Write},
        process::Command,
        sync::{
            Arc,
            atomic::{AtomicBool, AtomicUsize, Ordering},
        },
        time::{Duration, Instant},
    };

    fn restored(original: &termios::Termios) -> local_agent_terminal::Result<()> {
        let current = termios::tcgetattr(io::stdin())?;
        assert_eq!(current.input_modes, original.input_modes);
        assert_eq!(current.output_modes, original.output_modes);
        assert_eq!(current.control_modes, original.control_modes);
        assert_eq!(current.local_modes, original.local_modes);
        assert_eq!(
            format!("{:?}", current.special_codes),
            format!("{:?}", original.special_codes)
        );
        assert_eq!(current.input_speed(), original.input_speed());
        assert_eq!(current.output_speed(), original.output_speed());
        Ok(())
    }

    struct HostView {
        mode: String,
        original: termios::Termios,
        stdout_flags: rustix::fs::OFlags,
        done: bool,
        action: &'static str,
    }
    impl View for HostView {
        fn working(&self) -> bool {
            self.mode == "host-interrupt"
        }
        fn clear_editor(&mut self) {
            self.action = "clear";
            self.done = true;
        }
        fn cancel(&mut self) {
            self.action = "cancel";
            self.done = true;
        }
        fn disconnect(&mut self) {
            self.action = "disconnect";
            self.done = true;
        }
        fn updates(&mut self) -> local_agent_terminal::Result<bool> {
            if self.mode == "default-after-update-error" {
                local_agent_terminal::fail("HOST_UPDATE_FAILURE")
            } else {
                Ok(false)
            }
        }
        fn finished(&self) -> bool {
            self.done
        }
        fn finish(&mut self) -> local_agent_terminal::Result<()> {
            if self.mode == "default-after-finish-error" {
                local_agent_terminal::fail("HOST_FINISH_FAILURE")
            } else {
                Ok(())
            }
        }
        fn after_restore(
            &mut self,
            terminal: &Terminal,
            _: (usize, usize),
        ) -> local_agent_terminal::Result<()> {
            restored(&self.original)?;
            match self.mode.as_str() {
                "host-interrupt" => assert_eq!(self.action, "cancel"),
                "host-idle-interrupt" => assert_eq!(self.action, "clear"),
                "host-terminate" => assert_eq!(self.action, "disconnect"),
                _ => (),
            }
            terminal.write_restored(b"HOST_RESTORED\n")?;
            if self.mode == "host-output-signal" {
                let result = terminal.write_restored(&vec![b'X'; 4 * 1024 * 1024]);
                assert_eq!(fcntl_getfl(io::stdout())?, self.stdout_flags);
                result?;
            }
            if self.mode == "default-after-output-error" {
                local_agent_terminal::fail("HOST_OUTPUT_FAILURE")
            } else {
                Ok(())
            }
        }
        fn quitting(&self) -> bool {
            true
        }
        fn key(
            &mut self,
            _: Key,
            _: &mut Terminal,
            _: &mut Input,
        ) -> local_agent_terminal::Result<()> {
            Ok(())
        }
        fn error(&mut self, _: &(dyn std::error::Error + Send + Sync)) {}
        fn take_discard_keys(&mut self) -> bool {
            false
        }
        fn frame(&self, _: (usize, usize)) -> String {
            "HOST_EVENT_READY\n".into()
        }
    }

    if let Ok(mode) = std::env::var("LOCAL_AGENT_HOST_SIGNAL_CASE") {
        let flag = Arc::new(AtomicUsize::new(0));
        if mode == "pipes" {
            let initialized = AtomicBool::new(false);
            flag.store(99, Ordering::SeqCst);
            let result = local_agent_terminal::run_with_signal_policy::<HostView>(
                SignalPolicy::HostManaged(flag.clone()),
                || {
                    initialized.store(true, Ordering::SeqCst);
                    local_agent_terminal::fail("Constructor must not run for pipes")
                },
            );
            assert!(result.unwrap_err().is::<TerminalRequired>());
            assert!(!initialized.load(Ordering::SeqCst));
            assert_eq!(flag.load(Ordering::SeqCst), 99);
            println!("HOST_PIPES_REJECTED");
            return Ok(());
        }
        let original = termios::tcgetattr(io::stdin())?;
        let stdout_flags = fcntl_getfl(io::stdout())?;
        // These registrations belong to the embedding application and outlive
        // the terminal. Default-disposition cases deliberately install none.
        let mut registrations = Vec::new();
        if mode.starts_with("host-") {
            for signal in [
                signal_hook::consts::SIGINT,
                signal_hook::consts::SIGTERM,
                signal_hook::consts::SIGHUP,
                signal_hook::consts::SIGQUIT,
            ] {
                registrations.push(signal_hook::flag::register_usize(
                    signal,
                    flag.clone(),
                    signal as usize,
                )?);
            }
        }
        let result = local_agent_terminal::run_with_signal_policy(
            SignalPolicy::HostManaged(flag.clone()),
            || {
                if mode == "default-after-init-error" {
                    local_agent_terminal::fail("HOST_INIT_FAILURE")
                } else {
                    Ok(HostView {
                        mode: mode.clone(),
                        original: original.clone(),
                        stdout_flags,
                        done: !matches!(
                            mode.as_str(),
                            "host-interrupt" | "host-idle-interrupt" | "host-terminate"
                        ),
                        action: "none",
                    })
                }
            },
        );
        let expected_error = match mode.as_str() {
            "default-after-init-error" => Some("HOST_INIT_FAILURE"),
            "default-after-update-error" => Some("HOST_UPDATE_FAILURE"),
            "default-after-finish-error" => Some("HOST_FINISH_FAILURE"),
            "default-after-output-error" => Some("HOST_OUTPUT_FAILURE"),
            "host-output-signal" => Some("Exit output cancelled by terminal signal"),
            _ => None,
        };
        if let Some(expected) = expected_error {
            assert!(result.unwrap_err().to_string().contains(expected));
            println!("HOST_EXPECTED_ERROR_OK");
        } else {
            result?;
        }
        restored(&original)?;
        assert_eq!(fcntl_getfl(io::stdout())?, stdout_flags);
        if mode == "host-output-signal" {
            assert_eq!(
                flag.swap(0, Ordering::SeqCst),
                signal_hook::consts::SIGTERM as usize
            );
        } else {
            assert_eq!(flag.load(Ordering::SeqCst), 0);
        }
        println!("HOST_CONTINUE_READY");
        io::stdout().flush()?;
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline {
            if mode.starts_with("host-") && flag.load(Ordering::SeqCst) != 0 {
                assert_eq!(
                    flag.load(Ordering::SeqCst),
                    signal_hook::consts::SIGTERM as usize
                );
                assert_eq!(registrations.len(), 4);
                println!("HOST_CALLBACK_OK");
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        return local_agent_terminal::fail("Host signal was lost after terminal return");
    }
    let result = Command::new("python3")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/host_signal_contract.py"
        ))
        .arg(std::env::current_exe()?)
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
    panic!("The host signal lifecycle contract requires Unix");
}
