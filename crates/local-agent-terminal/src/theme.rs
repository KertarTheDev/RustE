//! Presentation palettes. No file loading, terminal probing or I/O.
use std::sync::Arc;
mod colors;
pub use colors::{Background, Color, ColorMode, Colors, Foreground};

/// An RGB color. Channels are bytes; no caller-supplied terminal controls enter
/// a palette. Frontends own parsing, resource selection and color policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}
impl Rgb {
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }
    fn foreground_sgr(self) -> String {
        format!("38;2;{};{};{}", self.red, self.green, self.blue)
    }
}

/// Colors for semantic code classes, independent of the embedded grammars.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SyntaxColors {
    pub code: Rgb,
    pub keyword: Rgb,
    pub string: Rgb,
    pub number: Rgb,
    pub comment: Rgb,
    pub function: Rgb,
    pub type_name: Rgb,
    pub variable: Rgb,
    pub operator: Rgb,
    pub punctuation: Rgb,
    pub addition: Rgb,
    pub deletion: Rgb,
}
impl SyntaxColors {
    /// The existing compiled dark syntax colors, useful as override defaults.
    pub const DARK: Self = Self {
        code: Rgb::new(136, 192, 208),
        keyword: Rgb::new(180, 142, 173),
        string: Rgb::new(163, 190, 140),
        number: Rgb::new(235, 203, 139),
        comment: Rgb::new(129, 143, 162),
        function: Rgb::new(143, 188, 187),
        type_name: Rgb::new(136, 192, 208),
        variable: Rgb::new(216, 222, 233),
        operator: Rgb::new(235, 203, 139),
        punctuation: Rgb::new(129, 143, 162),
        addition: Rgb::new(163, 190, 140),
        deletion: Rgb::new(191, 97, 106),
    };
    /// The existing compiled light syntax colors, useful as override defaults.
    pub const LIGHT: Self = Self {
        code: Rgb::new(0, 92, 127),
        keyword: Rgb::new(111, 66, 153),
        string: Rgb::new(24, 107, 48),
        number: Rgb::new(133, 77, 14),
        comment: Rgb::new(87, 96, 106),
        function: Rgb::new(0, 80, 164),
        type_name: Rgb::new(0, 92, 127),
        variable: Rgb::new(36, 41, 47),
        operator: Rgb::new(133, 77, 14),
        punctuation: Rgb::new(87, 96, 106),
        addition: Rgb::new(24, 107, 48),
        deletion: Rgb::new(164, 14, 38),
    };
}

/// Immutable caller-selected colors with prepared SGR strings. A palette holds
/// no text, resource path, settings, journal or provider state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    foreground: Rgb,
    background: Rgb,
    syntax: SyntaxColors,
    base_sgr: String,
    pub(crate) syntax_sgr: [String; 12],
}
impl Palette {
    pub fn new(foreground: Rgb, background: Rgb, syntax: SyntaxColors) -> Self {
        let base_sgr = format!(
            "\x1b[0;{};48;2;{};{};{}m",
            foreground.foreground_sgr(),
            background.red,
            background.green,
            background.blue
        );
        let syntax_sgr = [
            syntax.code,
            syntax.keyword,
            syntax.string,
            syntax.number,
            syntax.comment,
            syntax.function,
            syntax.type_name,
            syntax.variable,
            syntax.operator,
            syntax.punctuation,
            syntax.addition,
            syntax.deletion,
        ]
        .map(Rgb::foreground_sgr);
        Self {
            foreground,
            background,
            syntax,
            base_sgr,
            syntax_sgr,
        }
    }
    pub fn foreground(&self) -> Rgb {
        self.foreground
    }
    pub fn background(&self) -> Rgb {
        self.background
    }
    pub fn syntax_colors(&self) -> SyntaxColors {
        self.syntax
    }
}

/// A frontend-selected palette, independent of transcript/journal contents.
/// Clones share custom palettes; palette data cannot change under a live frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    /// Preserve the terminal's foreground/background and legacy ANSI colors.
    #[default]
    Terminal,
    Dark,
    Light,
    Custom(Arc<Palette>),
    /// Complete caller-authored semantic colors, with an explicit encoding mode.
    Colors(Arc<Colors>),
}

impl Theme {
    /// Select immutable caller-supplied colors without loading any resource.
    pub fn custom(palette: Palette) -> Self {
        Self::Custom(Arc::new(palette))
    }
    /// Select a complete semantic palette. No document or environment is read.
    pub fn colors(colors: Colors) -> Self {
        Self::Colors(Arc::new(colors))
    }
    /// Reset styles and establish the palette's foreground/background. Frontends
    /// can use this before clearing/drawing a frame, including its empty cells.
    /// Omit this for an initially color-disabled/inherited frame. Use
    /// `Theme::Terminal` once when restoring a previously selected palette.
    pub fn base_sgr(&self) -> &str {
        match self {
            Self::Terminal => "\x1b[0m",
            Self::Dark => "\x1b[0;38;2;216;222;233;48;2;32;36;44m",
            Self::Light => "\x1b[0;38;2;36;41;47;48;2;255;255;255m",
            Self::Custom(palette) => &palette.base_sgr,
            Self::Colors(colors) => colors.base_sgr(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_rgb_palette_prepares_only_typed_color_sequences() {
        let foreground = Rgb::new(0, 255, 17);
        let background = Rgb::new(255, 0, 255);
        let palette = Palette::new(foreground, background, SyntaxColors::DARK);
        assert_eq!(palette.foreground(), foreground);
        assert_eq!(palette.background(), background);
        assert_eq!(palette.syntax_colors(), SyntaxColors::DARK);
        let theme = Theme::custom(palette);
        assert_eq!(theme.base_sgr(), "\x1b[0;38;2;0;255;17;48;2;255;0;255m");
        assert_eq!(theme.clone(), theme);
        assert_eq!(
            theme,
            Theme::custom(Palette::new(foreground, background, SyntaxColors::DARK))
        );
        assert_ne!(
            theme,
            Theme::custom(Palette::new(foreground, background, SyntaxColors::LIGHT))
        );
    }

    #[test]
    fn owned_palette_snapshots_remain_send_and_sync() {
        fn shared<T: Send + Sync>() {}
        shared::<Palette>();
        shared::<Theme>();
        assert_eq!(Theme::default(), Theme::Terminal);
        assert_eq!(Theme::Terminal.base_sgr(), "\x1b[0m");
        assert_eq!(
            Theme::Dark.base_sgr(),
            "\x1b[0;38;2;216;222;233;48;2;32;36;44m"
        );
        assert_eq!(
            Theme::Light.base_sgr(),
            "\x1b[0;38;2;36;41;47;48;2;255;255;255m"
        );
    }
}
