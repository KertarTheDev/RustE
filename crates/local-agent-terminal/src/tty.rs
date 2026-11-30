//! Physical terminal and event loop, extracted from the native application.
use crate::{
    Result,
    editor::{Input, InputEvent, Key},
};
use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    termios::{self, OptionalActions, Termios},
};
use std::{
    io::{self, IsTerminal, Write},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
mod output;
pub struct TerminalRequired;
impl std::fmt::Debug for TerminalRequired {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
impl std::fmt::Display for TerminalRequired {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Interactive agent requires a terminal")
    }
}
impl std::error::Error for TerminalRequired {}

/// Select ownership of process signals before entering terminal mode.
#[derive(Clone, Default)]
pub enum SignalPolicy {
    /// Foreground-program behavior used by `run` and `Terminal::open`.
    /// Registers SIGINT, SIGTERM, SIGHUP and SIGQUIT for this terminal. The
    /// signal-hook dispatcher survives removal of its callbacks, so this mode
    /// reserves those signals for the remainder of the process lifetime.
    #[default]
    ProcessOwned,
    /// Consume a dedicated flag supplied by a continuing application host.
    /// The host owns handler registration/removal and keeps its forwarding
    /// active through `after_restore`. Zero means no event; SIGINT cancels
    /// work or clears the editor; any other nonzero value disconnects.
    /// The loop consumes events with an atomic swap, so use a separate flag
    /// from the host's own signal state. This mode installs no process hooks.
    HostManaged(Arc<AtomicUsize>),
}

/// Optional physical pointer reporting. Existing views keep it disabled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MouseTracking {
    #[default]
    Disabled,
    ButtonMotion,
    AllMotion,
}
// XTerm XTSAVE/XTRESTORE preserves the parent's current modes. Explicit resets
// also leave reporting off on terminals that ignore save/restore. Save once per
// active terminal period; suspend restores before a prompt or after_restore.
const MOUSE_SAVE: &str = "\x1b[?9;1000;1001;1002;1003;1004;1005;1006;1015;1016s";
const MOUSE_DISABLE: &str = "\x1b[?9;1000;1001;1002;1003;1004;1005;1006;1015;1016l";
const MOUSE_RESTORE: &str = "\x1b[?9;1000;1001;1002;1003;1004;1005;1006;1015;1016r";
const MOUSE_BUTTON: &str = "\x1b[?1000h\x1b[?1002h\x1b[?1004h\x1b[?1006h";
const MOUSE_ALL: &str = "\x1b[?1000h\x1b[?1002h\x1b[?1003h\x1b[?1004h\x1b[?1006h";
pub struct Terminal {
    original: Termios,
    active: bool,
    registrations: Vec<signal_hook::SigId>,
    signal: Arc<AtomicUsize>,
    appearance_enabled: bool,
    appearance_subscribed: bool,
    appearance_generation: u64,
    mouse_requested: MouseTracking,
    mouse_active: MouseTracking,
    mouse_saved: bool,
}
impl Terminal {
    /// Open a foreground terminal with process-owned signal hooks.
    pub fn open() -> Result<Self> {
        Self::open_with_signal_policy(SignalPolicy::ProcessOwned)
    }
    /// Open with the caller's explicit signal ownership policy.
    pub fn open_with_signal_policy(policy: SignalPolicy) -> Result<Self> {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() || !io::stderr().is_terminal()
        {
            return Err(TerminalRequired.into());
        }
        let original = termios::tcgetattr(io::stdin())?;
        let (signal, process_owned) = match policy {
            SignalPolicy::ProcessOwned => (Arc::new(AtomicUsize::new(0)), true),
            SignalPolicy::HostManaged(signal) => (signal, false),
        };
        let mut terminal = Self {
            original,
            active: false,
            registrations: Vec::new(),
            signal,
            appearance_enabled: false,
            appearance_subscribed: false,
            appearance_generation: 0,
            mouse_requested: MouseTracking::Disabled,
            mouse_active: MouseTracking::Disabled,
            mouse_saved: false,
        };
        if process_owned {
            for signal in [
                signal_hook::consts::SIGINT,
                signal_hook::consts::SIGTERM,
                signal_hook::consts::SIGHUP,
                signal_hook::consts::SIGQUIT,
            ] {
                terminal
                    .registrations
                    .push(signal_hook::flag::register_usize(
                        signal,
                        terminal.signal.clone(),
                        signal as usize,
                    )?);
            }
        }
        terminal.resume()?;
        Ok(terminal)
    }
    /// Enter terminal mode once per active period. Repeated calls are no-ops.
    /// If entry output fails after switching input modes, attempt restoration
    /// before returning the original error so a later retry can enter again.
    pub fn resume(&mut self) -> Result<()> {
        if self.active {
            return Ok(());
        }
        let mut raw = self.original.clone();
        raw.make_raw();
        termios::tcsetattr(io::stdin(), OptionalActions::Now, &raw)?;
        self.active = true;
        let result = (|| {
            // Push keyboard protocol so restoring it does not reset a parent's
            // protocol state. Unsupported terminals ignore these sequences.
            write!(io::stdout(), "\x1b[?1049h\x1b[?2004h\x1b[>1u\x1b[?25l")?;
            self.set_appearance_detection(self.appearance_enabled, false)?;
            self.set_mouse_tracking(self.mouse_requested)?;
            io::stdout().flush()?;
            Ok(())
        })();
        if result.is_err() {
            let _ = self.suspend();
        }
        result
    }
    /// Restore a suspended terminal once, including after failed entry output.
    pub fn suspend(&mut self) -> Result<()> {
        if self.active {
            // Always restore termios, including when stdout is disconnected.
            let output = (|| -> io::Result<()> {
                if self.mouse_saved {
                    write!(io::stdout(), "{MOUSE_DISABLE}{MOUSE_RESTORE}")?;
                }
                if self.appearance_subscribed {
                    write!(io::stdout(), "\x1b[?2031l")?;
                }
                write!(
                    io::stdout(),
                    "\x1b[<u\x1b[?2004l\x1b[?25h\x1b[0m\x1b[?1049l"
                )?;
                io::stdout().flush()
            })();
            self.appearance_subscribed = false;
            self.mouse_active = MouseTracking::Disabled;
            self.mouse_saved = false;
            let mode = termios::tcsetattr(io::stdin(), OptionalActions::Now, &self.original);
            self.active = false;
            mode?;
            output?;
        }
        Ok(())
    }
    fn set_mouse_tracking(&mut self, requested: MouseTracking) -> Result<()> {
        self.mouse_requested = requested;
        if !self.active || self.mouse_active == requested {
            return Ok(());
        }
        if requested != MouseTracking::Disabled && !self.mouse_saved {
            write!(io::stdout(), "{MOUSE_SAVE}")?;
            self.mouse_saved = true;
        }
        write!(io::stdout(), "{MOUSE_DISABLE}")?;
        match requested {
            MouseTracking::Disabled => {}
            MouseTracking::ButtonMotion => write!(io::stdout(), "{MOUSE_BUTTON}")?,
            MouseTracking::AllMotion => write!(io::stdout(), "{MOUSE_ALL}")?,
        }
        self.mouse_active = requested;
        io::stdout().flush()?;
        Ok(())
    }
    pub fn signal_pending(&self) -> bool {
        self.signal.load(Ordering::SeqCst) != 0
    }
    fn set_appearance_detection(&mut self, enabled: bool, refresh: bool) -> Result<()> {
        self.appearance_enabled = enabled;
        if !self.active {
            return Ok(());
        }
        if enabled && (!self.appearance_subscribed || refresh) {
            if !self.appearance_subscribed {
                write!(io::stdout(), "\x1b[?2031h")?;
            }
            write!(io::stdout(), "\x1b[?996n\x1b]11;?\x07")?;
            self.appearance_subscribed = true;
            self.appearance_generation = self.appearance_generation.wrapping_add(1);
            io::stdout().flush()?;
        } else if !enabled && self.appearance_subscribed {
            write!(io::stdout(), "\x1b[?2031l")?;
            self.appearance_subscribed = false;
            io::stdout().flush()?;
        }
        Ok(())
    }
    pub fn size(&self) -> (usize, usize) {
        termios::tcgetwinsize(io::stdout())
            .map(|w| {
                (
                    if w.ws_col == 0 {
                        80
                    } else {
                        (w.ws_col as usize).min(512)
                    },
                    if w.ws_row == 0 {
                        24
                    } else {
                        (w.ws_row as usize).min(200)
                    },
                )
            })
            .unwrap_or((80, 24))
    }
}
impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = self.suspend();
        for id in self.registrations.drain(..) {
            signal_hook::low_level::unregister(id);
        }
    }
}

/// Trusted application view/controller, not a model callback. The event loop
/// only feeds key events from the physical TTY; displayed text stays data.
pub trait View {
    /// Opt into physical mouse/focus packets. The default emits no mouse-mode
    /// controls. Views route original input packets separately from pasted text.
    fn mouse_tracking(&self) -> MouseTracking {
        MouseTracking::Disabled
    }
    /// Opt into nonblocking background/scheme queries and change notifications.
    /// Supply a fallback; None preserves the default query-free lifecycle.
    fn terminal_appearance(&self) -> Option<crate::TerminalScheme> {
        None
    }
    /// Change this trusted revision to request fresh detection after a human
    /// changes/reloads the selection. It is unrelated to input or saved history.
    fn terminal_appearance_generation(&self) -> u64 {
        0
    }
    /// Typed TTY metadata, independent of input bindings or model callbacks.
    /// Return true only when the trusted view needs repainting.
    fn terminal_theme_changed(&mut self, _scheme: crate::TerminalScheme) -> Result<bool> {
        Ok(false)
    }
    fn working(&self) -> bool;
    fn clear_editor(&mut self);
    fn cancel(&mut self);
    fn disconnect(&mut self);
    fn updates(&mut self) -> Result<bool>;
    fn finished(&self) -> bool;
    /// Finish accepted application metadata before the terminal exits. Errors
    /// still restore the physical terminal and return to the caller.
    fn finish(&mut self) -> Result<()> {
        Ok(())
    }
    /// Called once after a finished view's terminal mode and alternate screen
    /// are restored. The chosen signal source remains active through this hook;
    /// use `Terminal::write_restored` for bounded, cancellable exit output.
    /// The hook must sanitize untrusted text and bound any other work itself.
    /// It also runs when `finish` fails, preserving that error if both hooks fail.
    /// Construction, event-loop and terminal-restoration failures skip it.
    fn after_restore(&mut self, _terminal: &Terminal, _size: (usize, usize)) -> Result<()> {
        Ok(())
    }
    fn quitting(&self) -> bool;
    /// Handle a physical semantic key. Rejections are reported to `error` and
    /// leave the loop running, including Escape resolved by its idle deadline.
    fn key(&mut self, key: Key, terminal: &mut Terminal, input: &mut Input) -> Result<()>;
    /// Opt into complete key packets for frontend-owned bindings. Existing
    /// views keep the historical semantic stream, including text batching.
    fn use_input_events(&self) -> bool {
        false
    }
    /// Called only when `use_input_events` is true. The default implementation
    /// keeps semantic fallback behavior and ignores unbound physical packets.
    /// Bracketed paste is a separate literal event, never a shortcut packet.
    /// Rejections, including expired Escape events, are reported to `error`.
    fn input_event(
        &mut self,
        event: InputEvent,
        terminal: &mut Terminal,
        input: &mut Input,
    ) -> Result<()> {
        if let Some(key) = event.into_key() {
            self.key(key, terminal, input)?;
        }
        Ok(())
    }
    /// Report a rejected input action without ending the loop. Sanitize any
    /// error text before displaying it. Loop I/O and lifecycle-hook failures
    /// instead propagate to the caller of `run`.
    fn error(&mut self, error: &(dyn std::error::Error + Send + Sync));
    fn take_discard_keys(&mut self) -> bool;
    fn frame(&self, size: (usize, usize)) -> String;
}

enum Dispatch {
    Key(Key),
    Event(InputEvent),
}
impl Dispatch {
    fn deliver<V: View>(
        self,
        ui: &mut V,
        terminal: &mut Terminal,
        input: &mut Input,
    ) -> Result<()> {
        match self {
            Self::Key(key) => ui.key(key, terminal, input),
            Self::Event(event) => ui.input_event(event, terminal, input),
        }
    }
}

/// Verify stdin/stdout/stderr are terminals before constructing application
/// state. Terminal restoration also runs if construction or the loop fails.
/// This foreground entry point uses process-owned signal hooks; continuing
/// hosts select their own forwarding with `run_with_signal_policy`.
pub fn run<V: View>(initialize: impl FnOnce() -> Result<V>) -> Result<()> {
    run_with_signal_policy(SignalPolicy::ProcessOwned, initialize)
}

/// Run with explicit signal ownership. Host-managed forwarding is consumed
/// during the loop and observed through restored-shell output; its handler
/// registrations remain entirely owned by the caller on every return path.
pub fn run_with_signal_policy<V: View>(
    policy: SignalPolicy,
    initialize: impl FnOnce() -> Result<V>,
) -> Result<()> {
    let mut terminal = Terminal::open_with_signal_policy(policy)?;
    let mut ui = initialize()?;
    let mut input = Input::default();
    let mut dirty = true;
    let mut size = terminal.size();
    let mut last_input = Instant::now();
    let mut last_frame = Instant::now() - Duration::from_secs(1);
    let mut appearance = crate::appearance::Detection::default();
    let mut appearance_request_generation = None;
    let finish_result = loop {
        let signal = terminal.signal.swap(0, Ordering::SeqCst);
        if signal != 0 {
            if signal == signal_hook::consts::SIGINT as usize {
                if ui.working() {
                    ui.cancel();
                } else {
                    ui.clear_editor();
                }
            } else {
                ui.disconnect();
            }
            dirty = true;
        }
        dirty |= ui.updates()?;
        if ui.finished() {
            break ui.finish();
        }
        terminal.set_mouse_tracking(ui.mouse_tracking())?;
        let request = ui.terminal_appearance();
        let generation = request.map(|_| ui.terminal_appearance_generation());
        let refresh = generation.is_some() && generation != appearance_request_generation;
        appearance_request_generation = generation;
        terminal.set_appearance_detection(request.is_some(), refresh)?;
        if let Some(scheme) =
            appearance.configure(request, terminal.appearance_generation, Instant::now())
        {
            dirty |= ui.terminal_theme_changed(scheme)?;
        }
        if let Some(scheme) = appearance.poll(Instant::now()) {
            dirty |= ui.terminal_theme_changed(scheme)?;
        }
        let now_size = terminal.size();
        if size != now_size {
            size = now_size;
            dirty = true;
        }
        if dirty && last_frame.elapsed() >= Duration::from_millis(33) {
            write!(io::stdout(), "{}", ui.frame(size))?;
            io::stdout().flush()?;
            dirty = false;
            last_frame = Instant::now();
        }
        let stdin = io::stdin();
        let mut fds = [PollFd::new(&stdin, PollFlags::IN)];
        match poll(
            &mut fds,
            Some(&Timespec {
                tv_sec: 0,
                tv_nsec: 20_000_000,
            }),
        ) {
            Err(rustix::io::Errno::INTR) => continue,
            Err(e) => return Err(e.into()),
            Ok(0) => {
                if last_input.elapsed() >= Duration::from_millis(100) {
                    let event = if ui.use_input_events() {
                        input.expire_escape_event().map(Dispatch::Event)
                    } else {
                        input.expire_escape().map(Dispatch::Key)
                    };
                    if let Some(event) = event {
                        if let Err(error) = event.deliver(&mut ui, &mut terminal, &mut input) {
                            ui.error(error.as_ref());
                        }
                        ui.take_discard_keys();
                        dirty = true;
                    }
                }
            }
            Ok(_) => {
                if fds[0]
                    .revents()
                    .intersects(PollFlags::HUP | PollFlags::ERR | PollFlags::NVAL)
                {
                    ui.disconnect();
                    continue;
                }
                let mut bytes = [0; 4096];
                let count = match rustix::io::read(&stdin, &mut bytes[..]) {
                    Ok(n) => n,
                    Err(rustix::io::Errno::INTR) => continue,
                    Err(e) => return Err(e.into()),
                };
                if count == 0 {
                    ui.disconnect();
                    continue;
                }
                last_input = Instant::now();
                let events: Vec<_> = if ui.use_input_events() {
                    input
                        .feed_events(&bytes[..count])
                        .into_iter()
                        .map(Dispatch::Event)
                        .collect()
                } else {
                    input
                        .feed(&bytes[..count])
                        .into_iter()
                        .map(Dispatch::Key)
                        .collect()
                };
                for response in input.take_terminal_responses().into_iter().flatten() {
                    if let Some(scheme) = appearance.response(response, Instant::now()) {
                        ui.terminal_theme_changed(scheme)?;
                    }
                }
                for event in events {
                    if let Err(e) = event.deliver(&mut ui, &mut terminal, &mut input) {
                        ui.error(e.as_ref());
                    }
                    if ui.take_discard_keys() {
                        break;
                    }
                    if ui.quitting() {
                        break;
                    }
                }
                dirty = true;
            }
        }
    };
    terminal.suspend()?;
    let output_result = ui.after_restore(&terminal, size);
    finish_result.and(output_result)
}
