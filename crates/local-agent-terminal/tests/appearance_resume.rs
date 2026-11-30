//! Optional appearance subscription across a real temporary terminal restore.
#![cfg(unix)]
use local_agent_terminal::{
    Result, Terminal, TerminalScheme, View,
    editor::{Input, Key},
};

#[test]
fn appearance_queries_and_notifications_resume_after_temporary_terminal_restore() {
    let result = std::process::Command::new("python3")
        .args(["-c", include_str!("appearance_resume_fixture.py")])
        .arg(std::env::current_exe().unwrap())
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("APPEARANCE_RESUME_PASSED"));
}

#[test]
#[ignore = "child controller, invoked only through the bounded private PTY fixture"]
fn appearance_resume_child() {
    struct Fixture {
        scheme: TerminalScheme,
        cycles: usize,
        done: bool,
    }
    impl View for Fixture {
        fn terminal_appearance(&self) -> Option<TerminalScheme> {
            Some(self.scheme)
        }
        fn terminal_theme_changed(&mut self, scheme: TerminalScheme) -> Result<bool> {
            self.scheme = scheme;
            Ok(true)
        }
        fn working(&self) -> bool {
            false
        }
        fn clear_editor(&mut self) {}
        fn cancel(&mut self) {}
        fn disconnect(&mut self) {
            self.done = true;
        }
        fn updates(&mut self) -> Result<bool> {
            Ok(false)
        }
        fn finished(&self) -> bool {
            self.done
        }
        fn quitting(&self) -> bool {
            self.done
        }
        fn take_discard_keys(&mut self) -> bool {
            false
        }
        fn key(&mut self, key: Key, terminal: &mut Terminal, _input: &mut Input) -> Result<()> {
            match key {
                Key::Redraw => {
                    terminal.suspend()?;
                    terminal.resume()?;
                    self.cycles += 1;
                }
                Key::Eof => self.done = true,
                _ => {}
            }
            Ok(())
        }
        fn error(&mut self, error: &(dyn std::error::Error + Send + Sync)) {
            panic!("Unexpected appearance fixture error: {error}");
        }
        fn frame(&self, _size: (usize, usize)) -> String {
            format!("\nAPPEARANCE_RESUME {:?} {}\n", self.scheme, self.cycles)
        }
    }
    local_agent_terminal::run(|| {
        Ok(Fixture {
            scheme: TerminalScheme::Dark,
            cycles: 0,
            done: false,
        })
    })
    .unwrap();
}
