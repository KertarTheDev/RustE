//! Typed semantic colors. No text, filesystem, terminal probing or I/O.
// RGB-to-indexed approximation is adapted from Pi 0.85.1, commit
// 71dca871bc80b6bc97be37f0ca3189399d651fff, theme/theme.ts.
// Retain LICENSES/Pi-MIT.txt and Pi-reference.json with this implementation.
use super::Rgb;

/// How explicit RGB colors are encoded. Indexed/default colors keep their form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorMode {
    #[default]
    TrueColor,
    Ansi256,
}

/// An authored color, preserving the terminal's indexed/default semantics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Color {
    #[default]
    Default,
    Indexed(u8),
    Rgb(Rgb),
}
impl From<Rgb> for Color {
    fn from(value: Rgb) -> Self {
        Self::Rgb(value)
    }
}
impl Color {
    fn codes(self, mode: ColorMode, foreground: bool) -> String {
        let prefix = if foreground { 38 } else { 48 };
        match self {
            Self::Default => if foreground { "39" } else { "49" }.into(),
            Self::Indexed(index) => format!("{prefix};5;{index}"),
            Self::Rgb(rgb) => match mode {
                ColorMode::TrueColor => {
                    format!("{prefix};2;{};{};{}", rgb.red, rgb.green, rgb.blue)
                }
                ColorMode::Ansi256 => format!("{prefix};5;{}", index256(rgb)),
            },
        }
    }
    /// A renderer-owned foreground sequence containing only typed numeric data.
    pub fn foreground_sgr(self, mode: ColorMode) -> String {
        format!("\x1b[{}m", self.codes(mode, true))
    }
    /// A renderer-owned background sequence containing only typed numeric data.
    pub fn background_sgr(self, mode: ColorMode) -> String {
        format!("\x1b[{}m", self.codes(mode, false))
    }
}

fn distance(left: Rgb, right: Rgb) -> f64 {
    let dr = f64::from(left.red) - f64::from(right.red);
    let dg = f64::from(left.green) - f64::from(right.green);
    let db = f64::from(left.blue) - f64::from(right.blue);
    dr * dr * 0.299 + dg * dg * 0.587 + db * db * 0.114
}
fn index256(rgb: Rgb) -> u8 {
    const CUBE: [u8; 6] = [0, 95, 135, 175, 215, 255];
    let nearest = |value: u8| {
        CUBE.iter()
            .enumerate()
            .min_by_key(|(_, candidate)| value.abs_diff(**candidate))
            .unwrap()
            .0
    };
    let r = nearest(rgb.red);
    let g = nearest(rgb.green);
    let b = nearest(rgb.blue);
    let cube = Rgb::new(CUBE[r], CUBE[g], CUBE[b]);
    let cube_index = 16 + 36 * r + 6 * g + b;
    let gray =
        (0.299 * f64::from(rgb.red) + 0.587 * f64::from(rgb.green) + 0.114 * f64::from(rgb.blue))
            .round() as i32;
    let gray_index = (0..24)
        .min_by_key(|index| (gray - (8 + index * 10)).abs())
        .unwrap();
    let value = (8 + gray_index * 10) as u8;
    let gray_color = Rgb::new(value, value, value);
    let channels = [rgb.red, rgb.green, rgb.blue];
    let spread = channels.iter().max().unwrap() - channels.iter().min().unwrap();
    if spread < 10 && distance(rgb, gray_color) < distance(rgb, cube) {
        232 + gray_index as u8
    } else {
        cube_index as u8
    }
}

macro_rules! slots {
    ($name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(usize)]
        pub enum $name { $($variant),+ }
        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];
            pub const COUNT: usize = Self::ALL.len();
            pub const fn name(self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }
            pub fn from_name(name: &str) -> Option<Self> {
                match name { $($text => Some(Self::$variant)),+, _ => None }
            }
        }
    };
}
slots! { Foreground {
    Accent => "accent",
    BashMode => "bashMode",
    Border => "border",
    BorderAccent => "borderAccent",
    BorderMuted => "borderMuted",
    CustomMessageLabel => "customMessageLabel",
    CustomMessageText => "customMessageText",
    Dim => "dim",
    Error => "error",
    MdCode => "mdCode",
    MdCodeBlock => "mdCodeBlock",
    MdCodeBlockBorder => "mdCodeBlockBorder",
    MdHeading => "mdHeading",
    MdHr => "mdHr",
    MdLink => "mdLink",
    MdLinkUrl => "mdLinkUrl",
    MdListBullet => "mdListBullet",
    MdQuote => "mdQuote",
    MdQuoteBorder => "mdQuoteBorder",
    Muted => "muted",
    ScrollbarThumb => "scrollbarThumb",
    ScrollbarTrack => "scrollbarTrack",
    SearchMatchText => "searchMatchText",
    Success => "success",
    SyntaxComment => "syntaxComment",
    SyntaxFunction => "syntaxFunction",
    SyntaxKeyword => "syntaxKeyword",
    SyntaxNumber => "syntaxNumber",
    SyntaxOperator => "syntaxOperator",
    SyntaxPunctuation => "syntaxPunctuation",
    SyntaxString => "syntaxString",
    SyntaxType => "syntaxType",
    SyntaxVariable => "syntaxVariable",
    Text => "text",
    ThinkingHigh => "thinkingHigh",
    ThinkingLow => "thinkingLow",
    ThinkingMax => "thinkingMax",
    ThinkingMedium => "thinkingMedium",
    ThinkingMinimal => "thinkingMinimal",
    ThinkingOff => "thinkingOff",
    ThinkingText => "thinkingText",
    ThinkingXhigh => "thinkingXhigh",
    ToolDiffAdded => "toolDiffAdded",
    ToolDiffContext => "toolDiffContext",
    ToolDiffRemoved => "toolDiffRemoved",
    ToolOutput => "toolOutput",
    ToolTitle => "toolTitle",
    UserMessageText => "userMessageText",
    Warning => "warning",
} }
slots! { Background {
    SelectedBg => "selectedBg",
    SearchMatchBg => "searchMatchBg",
    UserMessageBg => "userMessageBg",
    CustomMessageBg => "customMessageBg",
    ToolPendingBg => "toolPendingBg",
    ToolSuccessBg => "toolSuccessBg",
    ToolErrorBg => "toolErrorBg",
} }

/// An immutable complete semantic palette, prepared without resource loading.
/// Frontends resolve document aliases/fallbacks and choose the explicit mode.
/// The base keeps the terminal background and uses the semantic text color.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Colors {
    foreground: [Color; Foreground::COUNT],
    background: [Color; Background::COUNT],
    foreground_sgr: [String; Foreground::COUNT],
    background_sgr: [String; Background::COUNT],
    mode: ColorMode,
    base_sgr: String,
}
impl Colors {
    pub fn new(
        foreground: [Color; Foreground::COUNT],
        background: [Color; Background::COUNT],
        mode: ColorMode,
    ) -> Self {
        let foreground_sgr = foreground.map(|color| color.foreground_sgr(mode));
        let background_sgr = background.map(|color| color.background_sgr(mode));
        let text = foreground[Foreground::Text as usize].codes(mode, true);
        let base_sgr = format!("\x1b[0;{text};49m");
        Self {
            foreground,
            background,
            foreground_sgr,
            background_sgr,
            mode,
            base_sgr,
        }
    }
    pub fn mode(&self) -> ColorMode {
        self.mode
    }
    pub fn foreground(&self, slot: Foreground) -> Color {
        self.foreground[slot as usize]
    }
    pub fn background(&self, slot: Background) -> Color {
        self.background[slot as usize]
    }
    pub fn foreground_sgr(&self, slot: Foreground) -> &str {
        &self.foreground_sgr[slot as usize]
    }
    pub fn background_sgr(&self, slot: Background) -> &str {
        &self.background_sgr[slot as usize]
    }
    pub(crate) fn base_sgr(&self) -> &str {
        &self.base_sgr
    }
    pub(crate) fn foreground_codes(&self, slot: Foreground) -> &str {
        let sgr = self.foreground_sgr(slot);
        &sgr[2..sgr.len() - 1]
    }
}

#[cfg(test)]
mod tests;
