//! Trusted terminal input, lifecycle and bounded grapheme editing.
//! No model/provider, catalog or filesystem executor is selected by default.
pub use local_agent_core::{Result, fail};
pub mod appearance;
pub mod diff;
pub mod editor;
pub mod input;
pub mod keys;
pub mod search;
pub mod viewport;
pub use appearance::{TerminalResponse, TerminalScheme};
mod markdown;
mod math;
mod theme;
pub mod transcript;
pub use theme::{
    Background, Color, ColorMode, Colors, Foreground, Palette, Rgb, SyntaxColors, Theme,
};
#[cfg(unix)]
mod tty;
#[cfg(unix)]
pub use tty::{
    MouseTracking, SignalPolicy, Terminal, TerminalRequired, View, run, run_with_signal_policy,
};
