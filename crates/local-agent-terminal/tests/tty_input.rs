//! Real terminal-loop coverage for opted-in and unchanged semantic callers.
#![cfg(unix)]
use local_agent_terminal::{
    Result, Terminal, View,
    editor::{Input, InputEvent, Key},
};
use std::process::Command;

#[test]
fn physical_events_reach_the_view_without_losing_loop_controls() {
    check("events");
}

#[test]
fn existing_views_keep_semantic_input_and_terminal_restoration() {
    check("legacy");
}
#[test]
fn automatic_appearance_reports_stay_out_of_physical_key_events() {
    check("appearance-events");
}
#[test]
fn automatic_appearance_reports_work_for_legacy_semantic_views() {
    check("appearance-legacy");
}

#[test]
fn expired_escape_errors_are_reported_without_exiting_in_event_views() {
    check("escape-error-events");
}

#[test]
fn expired_escape_errors_are_reported_without_exiting_in_semantic_views() {
    check("escape-error-legacy");
}

fn check(mode: &str) {
    let result = Command::new("python3")
        .arg("-c")
        .arg(include_str!("tty_input_fixture.py"))
        .arg(std::env::current_exe().unwrap())
        .arg(mode)
        .output()
        .expect("Python PTY fixture must start");
    assert!(
        result.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("PTY input passed"));
}

#[test]
#[ignore = "child controller, invoked only by the bounded Python PTY fixture"]
fn tty_fixture_child() {
    let mode = std::env::var("TERMINAL_INPUT_FIXTURE_MODE").unwrap();
    local_agent_terminal::run(|| {
        Ok(Fixture {
            events: mode.contains("events"),
            appearance: mode.starts_with("appearance"),
            escape_error: mode.starts_with("escape-error"),
            log: Vec::new(),
            quit: false,
            discard: false,
        })
    })
    .unwrap();
}

struct Fixture {
    events: bool,
    appearance: bool,
    escape_error: bool,
    log: Vec<String>,
    quit: bool,
    discard: bool,
}
impl Fixture {
    fn react(&mut self, key: Key, input: &mut Input) -> Result<()> {
        match key {
            Key::Eof => self.quit = true,
            Key::Escape => {
                self.discard = true;
                if self.escape_error {
                    return Err(std::io::Error::other("fixture escape error").into());
                }
            }
            Key::Text(text) if text == "discard" => {
                self.discard = true;
                input.clear();
            }
            Key::End => return Err(std::io::Error::other("fixture error").into()),
            _ => {}
        }
        Ok(())
    }
}
impl View for Fixture {
    fn terminal_appearance(&self) -> Option<local_agent_terminal::TerminalScheme> {
        self.appearance
            .then_some(local_agent_terminal::TerminalScheme::Dark)
    }
    fn terminal_theme_changed(
        &mut self,
        scheme: local_agent_terminal::TerminalScheme,
    ) -> Result<bool> {
        self.log.push(format!("scheme:{scheme:?}"));
        Ok(true)
    }
    fn finish(&mut self) -> Result<()> {
        // The loop exits before repainting after EOF. Expose the final count
        // and action so the parent can detect trailing dispatch after quit.
        println!(
            "\nFINISH_EVENT_COUNT {}\n{}",
            self.log.len(),
            self.log.last().unwrap()
        );
        Ok(())
    }
    fn working(&self) -> bool {
        false
    }
    fn clear_editor(&mut self) {}
    fn cancel(&mut self) {}
    fn disconnect(&mut self) {
        self.quit = true;
    }
    fn updates(&mut self) -> Result<bool> {
        Ok(false)
    }
    fn finished(&self) -> bool {
        self.quit
    }
    fn quitting(&self) -> bool {
        self.quit
    }
    fn key(&mut self, key: Key, _: &mut Terminal, input: &mut Input) -> Result<()> {
        self.log.push(format!("semantic:{key:?}"));
        self.react(key, input)
    }
    fn use_input_events(&self) -> bool {
        self.events
    }
    fn input_event(
        &mut self,
        event: InputEvent,
        _: &mut Terminal,
        input: &mut Input,
    ) -> Result<()> {
        self.log.push(format!("event:{event:?}"));
        if let Some(key) = event.into_key() {
            self.react(key, input)?;
        }
        Ok(())
    }
    fn error(&mut self, error: &(dyn std::error::Error + Send + Sync)) {
        self.log.push(format!("error:{error}"));
    }
    fn take_discard_keys(&mut self) -> bool {
        std::mem::take(&mut self.discard)
    }
    fn frame(&self, _: (usize, usize)) -> String {
        format!(
            "\nINPUT_FRAME {}\n{}\nEND_FRAME\n",
            self.log.len(),
            self.log.join("\n")
        )
    }
}
