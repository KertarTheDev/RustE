//! Validated shortcut identifiers and individual TTY key packets. No action or
//! configuration policy lives here. Ordinary multi-character text and paste
//! must remain literal; decoding bytes does not establish a human identity.
use std::{fmt, str::FromStr};

const SHIFT: u32 = 1;
const ALT: u32 = 2;
const CTRL: u32 = 4;
const LOCKS: u32 = 64 | 128;

/// A named key or one Unicode character, optionally preceded by modifiers.
/// Empty modifier segments are refused. Use `+` or `plus` for the literal plus
/// key, and forms such as `ctrl++` or `ctrl+plus` when it is modified.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyId(String);
impl fmt::Display for KeyId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
impl FromStr for KeyId {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.is_empty() || value.len() > 64 || value.chars().any(char::is_whitespace) {
            return Err("Invalid key identifier".into());
        }
        let value = value.to_ascii_lowercase();
        if value.starts_with('+') && value != "+" {
            return Err("Empty key modifier".into());
        }
        let (prefix, name) = if let Some(prefix) = value.strip_suffix("++") {
            (prefix, "+")
        } else if value == "+" {
            ("", "+")
        } else {
            value.rsplit_once('+').unwrap_or(("", &value))
        };
        let mut flags = 0;
        if !prefix.is_empty() {
            for part in prefix.split('+') {
                let flag = match part {
                    "shift" => SHIFT,
                    "alt" => ALT,
                    "ctrl" => CTRL,
                    "super" => 8,
                    _ => return Err("Unknown key modifier".into()),
                };
                if flags & flag != 0 {
                    return Err("Repeated key modifier".into());
                }
                flags |= flag;
            }
        }
        let name = match name {
            "esc" => "escape",
            "return" => "enter",
            "pageup" => "pageUp",
            "pagedown" => "pageDown",
            "plus" => "+",
            name => name,
        };
        if !named(name) && !(name.chars().count() == 1 && !name.chars().any(char::is_control)) {
            return Err("Unknown key name".into());
        }
        Ok(id(name, flags).expect("validated modifier flags"))
    }
}
fn named(name: &str) -> bool {
    matches!(
        name,
        "escape"
            | "enter"
            | "tab"
            | "space"
            | "backspace"
            | "delete"
            | "insert"
            | "home"
            | "end"
            | "pageUp"
            | "pageDown"
            | "left"
            | "right"
            | "up"
            | "down"
            | "clear"
    ) || name
        .strip_prefix('f')
        .and_then(|v| v.parse::<u8>().ok())
        .is_some_and(|n| (1..=12).contains(&n) && name == format!("f{n}"))
}
fn id(name: &str, flags: u32) -> Option<KeyId> {
    let flags = flags & !LOCKS;
    if flags & !15 != 0 {
        return None;
    }
    let mut parts = Vec::new();
    for (flag, name) in [(SHIFT, "shift"), (CTRL, "ctrl"), (ALT, "alt"), (8, "super")] {
        if flags & flag != 0 {
            parts.push(name);
        }
    }
    parts.push(name);
    Some(KeyId(parts.join("+")))
}

/// One press/repeat packet. `text` is literal printable content, available only
/// without Ctrl/Alt/Super. Key identity may use an alternate base-layout code;
/// printable content always retains the actual character rather than that code.
#[derive(Debug, PartialEq, Eq)]
pub struct KeyPress {
    pub key: KeyId,
    pub text: Option<String>,
}

fn make(name: &str, flags: u32, text: Option<String>) -> Option<KeyPress> {
    Some(KeyPress {
        key: id(name, flags)?,
        text,
    })
}
fn scalar(code: u32) -> Option<char> {
    char::from_u32(code).filter(|c| !c.is_control())
}
fn code_name(code: u32) -> Option<String> {
    Some(match code {
        9 => "tab".into(),
        13 | 57414 => "enter".into(),
        27 => "escape".into(),
        32 => "space".into(),
        127 => "backspace".into(),
        // The keypad aliases are those in the pinned Pi parser.
        57399..=57408 => char::from_u32(code - 57399 + 48)?.to_string(),
        57409 => ".".into(),
        57410 => "/".into(),
        57411 => "*".into(),
        57412 => "-".into(),
        57413 => "+".into(),
        57415 => "=".into(),
        57416 => ",".into(),
        57417 => "left".into(),
        57418 => "right".into(),
        57419 => "up".into(),
        57420 => "down".into(),
        57421 => "pageUp".into(),
        57422 => "pageDown".into(),
        57423 => "home".into(),
        57424 => "end".into(),
        57425 => "insert".into(),
        57426 => "delete".into(),
        _ => scalar(code)?.to_string(),
    })
}
fn encoded(code: u32, shifted: Option<u32>, base: Option<u32>, flags: u32) -> Option<KeyPress> {
    let upper = (65..=90).contains(&code);
    let flags = if upper && flags & !LOCKS == 0 {
        flags | SHIFT
    } else {
        flags
    };
    let normalized = if upper { code + 32 } else { code };
    // Pi retains Latin/digit/symbol identity on remapped layouts, using a base
    // code only for other printable alphabets. Do not substitute it into text.
    let native = scalar(normalized);
    let use_base = native.is_some_and(|c| {
        !c.is_ascii_alphanumeric()
            && !c.is_ascii_punctuation()
            && c != ' '
            && !(0xe000..=0xf8ff).contains(&(c as u32))
    });
    let identity = if use_base {
        base.unwrap_or(normalized)
    } else {
        normalized
    };
    let name = code_name(identity)?;
    // Unknown private-use functional codes are not printable text/shortcuts.
    if name
        .chars()
        .any(|c| (0xe000..=0xf8ff).contains(&(c as u32)))
    {
        return None;
    }
    let text = if flags & !(SHIFT | LOCKS) == 0 {
        let print = if flags & SHIFT != 0 {
            shifted.unwrap_or(code)
        } else {
            code
        };
        let print = match print {
            57399..=57408 => print - 57399 + 48,
            57409 => 46,
            57410 => 47,
            57411 => 42,
            57412 => 45,
            57413 => 43,
            57415 => 61,
            57416 => 44,
            n => n,
        };
        scalar(print)
            .filter(|c| !(0xe000..=0xf8ff).contains(&(*c as u32)))
            .map(|c| c.to_string())
    } else {
        None
    };
    make(&name, flags, text)
}
fn modifiers(value: Option<&str>) -> Option<u32> {
    let Some(value) = value else { return Some(0) };
    let mut fields = value.split(':');
    let flags = match fields.next()? {
        "" => 0,
        value => value.parse::<u32>().ok()?.checked_sub(1)?,
    };
    if let Some(event) = fields.next()
        && !matches!(event, "1" | "2")
    {
        return None;
    }
    if fields.next().is_some() {
        return None;
    }
    Some(flags)
}

struct KittyKey {
    code: u32,
    shifted: Option<u32>,
    base: Option<u32>,
    flags: u32,
    text: Option<String>,
}
fn kitty(body: &str) -> Option<KittyKey> {
    let parts: Vec<_> = body.split(';').collect();
    if parts.len() > 3 {
        return None;
    }
    let codes: Vec<_> = parts[0].split(':').collect();
    if codes.len() > 3 {
        return None;
    }
    let code = codes[0].parse().ok()?;
    char::from_u32(code)?;
    let optional = |at: usize| -> Option<Option<u32>> {
        match codes.get(at) {
            None | Some(&"") => Some(None),
            Some(v) => Some(Some(v.parse().ok()?)),
        }
    };
    let flags = modifiers(parts.get(1).copied())?;
    id("a", flags)?; // Apply the same supported modifier mask to pure text.
    let text = match parts.get(2).copied() {
        None | Some("") => None,
        Some(value) => Some(
            value
                .split(':')
                .map(|n| scalar(n.parse().ok()?))
                .collect::<Option<String>>()?,
        ),
    };
    Some(KittyKey {
        code,
        shifted: optional(1)?,
        base: optional(2)?,
        flags,
        text,
    })
}
impl KittyKey {
    fn text(&self) -> Option<String> {
        if self.flags & !(SHIFT | LOCKS) != 0 {
            return None;
        }
        self.text.clone().or_else(|| {
            encoded(self.code, self.shifted, self.base, self.flags).and_then(|press| press.text)
        })
    }
}
/// The outer option validates a CSI-u packet; the inner option is its literal
/// text. Code zero can carry text without inventing a shortcut identifier.
pub(crate) fn kitty_text(sequence: &[u8]) -> Option<Option<String>> {
    if sequence.len() > 128 {
        return None;
    }
    let body = std::str::from_utf8(sequence)
        .ok()?
        .strip_prefix("\x1b[")?
        .strip_suffix('u')?;
    Some(kitty(body)?.text())
}
fn functional(final_byte: u8, number: u32) -> Option<String> {
    Some(match final_byte {
        b'A' => "up".into(),
        b'B' => "down".into(),
        b'C' => "right".into(),
        b'D' => "left".into(),
        b'H' => "home".into(),
        b'F' => "end".into(),
        b'P'..=b'S' => format!("f{}", final_byte - b'P' + 1),
        b'M' => "enter".into(),
        b'~' => match number {
            1 | 7 => "home".into(),
            4 | 8 => "end".into(),
            2 => "insert".into(),
            3 => "delete".into(),
            5 => "pageUp".into(),
            6 => "pageDown".into(),
            11..=15 => format!("f{}", number - 10),
            17..=21 => format!("f{}", number - 11),
            23..=24 => format!("f{}", number - 12),
            _ => return None,
        },
        _ => return None,
    })
}

// Finite legacy navigation aliases from the pinned Pi parser. Shared with the
// semantic input adapter so modifier identity and navigation stay consistent.
pub(crate) fn legacy_alias(sequence: &[u8]) -> Option<(&'static str, u32)> {
    match sequence {
        [27, b'[' | b'O', b'E'] => Some(("clear", 0)),
        [27, prefix @ (b'[' | b'O'), tail @ b'a'..=b'e'] => Some((
            match tail {
                b'a' => "up",
                b'b' => "down",
                b'c' => "right",
                b'd' => "left",
                _ => "clear",
            },
            if *prefix == b'[' { SHIFT } else { CTRL },
        )),
        [
            27,
            b'[',
            number @ (b'2' | b'3' | b'5' | b'6' | b'7' | b'8'),
            suffix @ (b'$' | b'^'),
        ] => Some((
            match number {
                b'2' => "insert",
                b'3' => "delete",
                b'5' => "pageUp",
                b'6' => "pageDown",
                b'7' => "home",
                _ => "end",
            },
            if *suffix == b'$' { SHIFT } else { CTRL },
        )),
        _ => None,
    }
}

/// Decode one complete key packet, never a text batch or bracketed paste.
/// Native legacy Enter/Alt+Enter ambiguity stays stable; no global negotiated
/// Kitty-mode state is inferred. Enhanced packets carry explicit modifiers.
pub fn decode(sequence: &[u8]) -> Option<KeyPress> {
    if sequence.is_empty() || sequence.len() > 128 {
        return None;
    }
    let sequence = std::str::from_utf8(sequence).ok()?;
    if let Some((name, flags)) = legacy_alias(sequence.as_bytes()) {
        return make(name, flags, None);
    }
    if let Some(body) = sequence.strip_prefix("\x1b[[") {
        let name = match body {
            "A" => "f1",
            "B" => "f2",
            "C" => "f3",
            "D" => "f4",
            "E" => "f5",
            "5~" => "pageUp",
            "6~" => "pageDown",
            _ => return None,
        };
        return make(name, 0, None);
    }
    if let Some(body) = sequence.strip_prefix("\x1b[") {
        let last = *body.as_bytes().last()?;
        if !last.is_ascii() {
            return None;
        }
        let parts: Vec<_> = body[..body.len() - 1].split(';').collect();
        if body == "Z" {
            return make("tab", SHIFT, None);
        }
        if last == b'u' {
            let key = kitty(&body[..body.len() - 1])?;
            let mut press = encoded(key.code, key.shifted, key.base, key.flags)?;
            press.text = key.text();
            return Some(press);
        }
        if last == b'~' && parts.first() == Some(&"27") {
            if parts.len() != 3 {
                return None;
            }
            return encoded(
                parts[2].parse().ok()?,
                None,
                None,
                modifiers(Some(parts[1]))?,
            );
        }
        if parts.len() > 2 {
            return None;
        }
        // CSI row;column R is a cursor-position reply. F3 uses SS3 R or
        // CSI 13~, so a terminal reply must not activate a configured F3 key.
        if last == b'R' {
            return None;
        }
        let n = if parts[0].is_empty() {
            1
        } else {
            parts[0].parse().ok()?
        };
        if last != b'~' && n != 1 {
            return None;
        }
        return make(
            &functional(last, n)?,
            modifiers(parts.get(1).copied())?,
            None,
        );
    }
    if let Some(body) = sequence.strip_prefix("\x1bO") {
        if body.len() != 1 {
            return None;
        }
        return make(&functional(body.as_bytes()[0], 1)?, 0, None);
    }
    if let Some(rest) = sequence.strip_prefix('\x1b')
        && !rest.is_empty()
    {
        if rest.chars().count() != 1 {
            return None;
        }
        if rest == "\x1b" {
            return make("[", CTRL | ALT, None);
        }
        let mut key = decode(rest.as_bytes())?;
        let (flags, name) = if let Some(name) = key.key.0.strip_prefix("ctrl+") {
            (CTRL, name)
        } else if let Some(name) = key.key.0.strip_prefix("shift+") {
            (SHIFT, name)
        } else {
            (0, key.key.0.as_str())
        };
        key.key = id(name, ALT | flags)?;
        key.text = None;
        return Some(key);
    }
    let mut chars = sequence.chars();
    let ch = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    match ch {
        '\x1b' => make("escape", 0, None),
        '\x00' => make("space", CTRL, None),
        '\t' => make("tab", 0, None),
        '\r' | '\n' => make("enter", 0, None),
        '\x08' | '\x7f' => make("backspace", 0, None),
        '\x1c' => make("\\", CTRL, None),
        '\x1d' => make("]", CTRL, None),
        '\x1e' => make("^", CTRL, None),
        '\x1f' => make("-", CTRL, None),
        c if ('\x01'..='\x1a').contains(&c) => {
            make(&char::from_u32(c as u32 + 96)?.to_string(), CTRL, None)
        }
        c if c.is_ascii_uppercase() => make(
            &c.to_ascii_lowercase().to_string(),
            SHIFT,
            Some(c.to_string()),
        ),
        c if !c.is_control() => make(
            if c == ' ' { "space" } else { sequence },
            0,
            Some(c.to_string()),
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
