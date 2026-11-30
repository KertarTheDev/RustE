//! Typed terminal appearance reports and nonblocking query precedence.
//! Parsing/luminance behavior follows pinned Pi 0.85.1 terminal-colors.ts and
//! theme.ts; retain LICENSES/Pi-MIT.txt and Pi-reference.json.
use crate::Rgb;
use std::time::{Duration, Instant};

fn trim(value: &str) -> &str {
    value.trim_matches(|ch:char|matches!(ch,'\u{0009}'..='\u{000d}'|'\u{0020}'|'\u{00a0}'|'\u{1680}'|'\u{2000}'..='\u{200a}'|'\u{2028}'|'\u{2029}'|'\u{202f}'|'\u{205f}'|'\u{3000}'|'\u{feff}'))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TerminalScheme {
    #[default]
    Dark,
    Light,
}
impl TerminalScheme {
    pub fn from_rgb(rgb: Rgb) -> Self {
        let linear = |value: u8| {
            let value = f64::from(value) / 255.0;
            if value <= 0.03928 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        if 0.2126 * linear(rgb.red) + 0.7152 * linear(rgb.green) + 0.0722 * linear(rgb.blue) >= 0.5
        {
            Self::Light
        } else {
            Self::Dark
        }
    }
    /// Original COLORFGBG fallback: use the final decimal-prefix index in range.
    pub fn from_colorfgbg(value: Option<&str>) -> Self {
        let index = value.unwrap_or("").split(';').rev().find_map(|part| {
            let part = trim(part);
            let (negative, part) = if let Some(part) = part.strip_prefix('-') {
                (true, part)
            } else {
                (false, part.strip_prefix('+').unwrap_or(part))
            };
            let digits = part.bytes().take_while(u8::is_ascii_digit).count();
            let value = part.get(..digits)?.parse::<u16>().ok()?;
            (!negative || value == 0)
                .then_some(value)
                .filter(|value| *value <= 255)
                .map(|value| value as u8)
        });
        index.map_or(Self::Dark, |index| Self::from_rgb(indexed_rgb(index)))
    }
}
fn indexed_rgb(index: u8) -> Rgb {
    const BASIC: [u32; 16] = [
        0x000000, 0x800000, 0x008000, 0x808000, 0x000080, 0x800080, 0x008080, 0xc0c0c0, 0x808080,
        0xff0000, 0x00ff00, 0xffff00, 0x0000ff, 0xff00ff, 0x00ffff, 0xffffff,
    ];
    if index < 16 {
        let value = BASIC[usize::from(index)];
        Rgb::new((value >> 16) as u8, (value >> 8) as u8, value as u8)
    } else if index < 232 {
        const CUBE: [u8; 6] = [0, 95, 135, 175, 215, 255];
        let at = usize::from(index - 16);
        Rgb::new(CUBE[at / 36], CUBE[(at / 6) % 6], CUBE[at % 6])
    } else {
        let value = 8 + 10 * (index - 232);
        Rgb::new(value, value, value)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalResponse {
    Background(Rgb),
    Scheme(TerminalScheme),
}
pub(crate) fn parse_response(bytes: &[u8]) -> Option<TerminalResponse> {
    match bytes {
        b"\x1b[?997;1n" => return Some(TerminalResponse::Scheme(TerminalScheme::Dark)),
        b"\x1b[?997;2n" => return Some(TerminalResponse::Scheme(TerminalScheme::Light)),
        _ => {}
    }
    let body = bytes.strip_prefix(b"\x1b]11;")?;
    let body = body
        .strip_suffix(b"\x07")
        .or_else(|| body.strip_suffix(b"\x1b\\"))?;
    if body.iter().any(|byte| matches!(byte, 7 | 27)) {
        return None;
    }
    let text = trim(std::str::from_utf8(body).ok()?);
    let channel = |hex: &str| -> Option<u8> {
        if hex.is_empty() || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let value = hex.bytes().fold(0.0, |sum, byte| {
            sum * 16.0 + f64::from((byte as char).to_digit(16).unwrap())
        });
        Some((value / (16_f64.powi(hex.len() as i32) - 1.0) * 255.0).round() as u8)
    };
    let rgb = if let Some(hex) = text.strip_prefix('#') {
        let width = match hex.len() {
            6 => 2,
            12 => 4,
            _ => return None,
        };
        if !hex.is_ascii() {
            return None;
        }
        Rgb::new(
            channel(&hex[..width])?,
            channel(&hex[width..width * 2])?,
            channel(&hex[width * 2..])?,
        )
    } else {
        let text = if text
            .get(..4)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("rgb:"))
        {
            &text[4..]
        } else if text
            .get(..5)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("rgba:"))
        {
            &text[5..]
        } else {
            text
        };
        let mut parts = text.split('/');
        Rgb::new(
            channel(parts.next()?)?,
            channel(parts.next()?)?,
            channel(parts.next()?)?,
        )
    };
    Some(TerminalResponse::Background(rgb))
}

/// A deadline bounds detection, not editor input. Scheme reports outrank a
/// concurrently received background reply; later scheme notifications stay live.
#[derive(Default)]
pub(crate) struct Detection {
    generation: Option<u64>,
    deadline: Option<Instant>,
    fallback: TerminalScheme,
    background: Option<TerminalScheme>,
    current: Option<TerminalScheme>,
}
impl Detection {
    pub(crate) fn configure(
        &mut self,
        request: Option<TerminalScheme>,
        generation: u64,
        now: Instant,
    ) -> Option<TerminalScheme> {
        let Some(fallback) = request else {
            *self = Self::default();
            return None;
        };
        if self.generation == Some(generation) {
            return None;
        }
        self.generation = Some(generation);
        self.deadline = Some(now + Duration::from_millis(500));
        self.fallback = fallback;
        self.background = None;
        self.publish(fallback)
    }
    fn publish(&mut self, scheme: TerminalScheme) -> Option<TerminalScheme> {
        if self.current == Some(scheme) {
            None
        } else {
            self.current = Some(scheme);
            Some(scheme)
        }
    }
    pub(crate) fn response(
        &mut self,
        response: TerminalResponse,
        now: Instant,
    ) -> Option<TerminalScheme> {
        self.generation?;
        match response {
            TerminalResponse::Scheme(scheme) => {
                self.deadline = None;
                self.background = None;
                self.publish(scheme)
            }
            TerminalResponse::Background(rgb) => {
                if self.deadline.is_some_and(|deadline| now <= deadline) {
                    self.background = Some(TerminalScheme::from_rgb(rgb));
                }
                None
            }
        }
    }
    pub(crate) fn poll(&mut self, now: Instant) -> Option<TerminalScheme> {
        if self.deadline.is_some_and(|deadline| now >= deadline) {
            self.deadline = None;
            let scheme = self.background.take().unwrap_or(self.fallback);
            self.publish(scheme)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests;
