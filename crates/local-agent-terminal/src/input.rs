//! Streaming physical TTY input with an optional semantic editor fallback.
//! Pi parser attribution and source references remain in NOTICE.md / LICENSES/.

const MAX_SEQUENCE: usize = 128;
use crate::editor::MAX_INPUT;

/// Decoded TTY input. This type does not authenticate a human: applications
/// must keep model/display data separate from the trusted TTY input channel.
#[derive(Debug, PartialEq, Eq)]
pub enum InputEvent {
    /// Ordinary text is batched as received, without inventing key boundaries.
    Text(String),
    /// Literal bracketed paste, including embedded controls or command text.
    Paste(String),
    /// Original complete key packet and the historical semantic fallback.
    /// `key` is absent for packets the legacy editor does not bind, such as F1
    /// and Ctrl+R. A frontend can inspect the packet for its own bindings.
    /// Key-release packets are omitted; press/repeat packets remain distinct.
    Key { sequence: Vec<u8>, key: Option<Key> },
}
impl InputEvent {
    pub fn into_key(self) -> Option<Key> {
        match self {
            Self::Text(text) => Some(Key::Text(text)),
            Self::Paste(text) => Some(Key::Paste(text)),
            Self::Key { key, .. } => key,
        }
    }
}

fn utf8_length(first: u8) -> usize {
    match first {
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => 1,
    }
}
fn sequence_release(sequence: &[u8]) -> bool {
    std::str::from_utf8(&sequence[2..sequence.len() - 1])
        .ok()
        .and_then(|body| body.split(';').nth(1))
        .is_some_and(|modifier| modifier.split(':').nth(1) == Some("3"))
}

#[derive(Debug, PartialEq, Eq)]
pub enum Key {
    Text(String),
    Paste(String),
    Enter,
    FollowUp,
    Newline,
    Escape,
    Cancel,
    Eof,
    Left,
    Right,
    WordLeft,
    WordRight,
    Up,
    Down,
    /// Frontend-bound history navigation, independent of the current line.
    HistoryPrevious,
    HistoryNext,
    Home,
    End,
    Backspace,
    Delete,
    KillWord,
    KillStart,
    KillEnd,
    Undo,
    Redo,
    Tab,
    PageUp,
    PageDown,
    Redraw,
    /// Frontend-owned control action; the editor leaves it untouched.
    Control(char),
}

#[derive(Default)]
pub struct Input {
    bytes: Vec<u8>,
    paste: Option<Vec<u8>>,
    overflow: bool,
    osc: Option<Vec<u8>>,
    osc_oversized: bool,
    responses: [Option<crate::TerminalResponse>; 2],
}
impl Input {
    /// At most one background and one scheme report per input batch. Terminal
    /// metadata is never emitted as a key, text or paste event.
    pub fn take_terminal_responses(&mut self) -> [Option<crate::TerminalResponse>; 2] {
        std::mem::take(&mut self.responses)
    }
    fn response(&mut self, bytes: &[u8]) -> bool {
        let Some(response) = crate::appearance::parse_response(bytes) else {
            return false;
        };
        let index = match response {
            crate::TerminalResponse::Background(_) => 0,
            crate::TerminalResponse::Scheme(_) => 1,
        };
        self.responses[index] = Some(response);
        true
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    /// Compatibility stream of semantic editor actions. Unknown key packets
    /// remain ignored; adjacent ordinary text retains its original batching.
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Key> {
        let mut keys = Vec::new();
        for event in self.feed_events(bytes) {
            match event {
                InputEvent::Text(text) => {
                    if let Some(Key::Text(previous)) = keys.last_mut() {
                        previous.push_str(&text);
                    } else {
                        keys.push(Key::Text(text));
                    }
                }
                event => {
                    if let Some(key) = event.into_key() {
                        keys.push(key);
                    }
                }
            }
        }
        keys
    }

    /// Decode physical TTY bytes without collapsing distinct key sequences.
    /// Ordinary text remains batched; bracketed paste never becomes a key.
    pub fn feed_events(&mut self, bytes: &[u8]) -> Vec<InputEvent> {
        self.bytes.extend_from_slice(bytes);
        let mut out = Vec::new();
        loop {
            if let Some(paste) = &mut self.paste {
                let end = b"\x1b[201~";
                let count = self.bytes.windows(end.len()).position(|w| w == end);
                let take = count.unwrap_or(self.bytes.len().saturating_sub(end.len() - 1));
                if paste.len() + take <= MAX_INPUT {
                    paste.extend_from_slice(&self.bytes[..take]);
                } else {
                    self.overflow = true;
                }
                self.bytes.drain(..take);
                if count.is_some() {
                    self.bytes.drain(..end.len());
                    let paste = self.paste.take().unwrap();
                    if !self.overflow {
                        out.push(InputEvent::Paste(
                            String::from_utf8_lossy(&paste)
                                .replace("\r\n", "\n")
                                .replace('\r', "\n"),
                        ));
                    }
                    self.overflow = false;
                    continue;
                }
                break;
            }
            if self.osc.is_some() {
                if self.osc.as_ref().is_some_and(|osc| osc.len() == 2)
                    && self
                        .bytes
                        .first()
                        .is_some_and(|byte| !byte.is_ascii_digit())
                {
                    self.osc = None;
                    out.push(InputEvent::Key {
                        sequence: vec![27, b']'],
                        key: None,
                    });
                    continue;
                }
                let end = self.bytes.iter().enumerate().find_map(|(at, byte)| {
                    if *byte == 7 {
                        Some(at + 1)
                    } else if *byte == 27 && self.bytes.get(at + 1) == Some(&b'\\') {
                        Some(at + 2)
                    } else {
                        None
                    }
                });
                let take = end.unwrap_or_else(|| {
                    self.bytes
                        .len()
                        .saturating_sub(usize::from(self.bytes.last() == Some(&27)))
                });
                let osc = self.osc.as_mut().unwrap();
                if !self.osc_oversized && osc.len().saturating_add(take) <= MAX_SEQUENCE {
                    osc.extend_from_slice(&self.bytes[..take]);
                } else {
                    osc.clear();
                    self.osc_oversized = true;
                }
                self.bytes.drain(..take);
                if end.is_some() {
                    let osc = self.osc.take().unwrap();
                    if !self.osc_oversized {
                        self.response(&osc);
                    }
                    self.osc_oversized = false;
                    continue;
                }
                break;
            }
            let Some(&first) = self.bytes.first() else {
                break;
            };
            if first == 27 {
                if self.bytes.len() < 2 {
                    break;
                }
                if self.bytes[1] == b']' {
                    self.bytes.drain(..2);
                    self.osc = Some(vec![27, b']']);
                    continue;
                }
                if self.bytes[1] == b'[' || self.bytes[1] == b'O' {
                    let final_at = if self.bytes.starts_with(b"\x1b[[") {
                        // Linux-console function keys and legacy page aliases
                        // have a second '[' before their final key bytes.
                        match &self.bytes[3..] {
                            [] | [b'5' | b'6'] => None,
                            [b'A'..=b'E', ..] => Some(3),
                            [b'5' | b'6', b'~', ..] => Some(4),
                            _ => Some(2),
                        }
                    } else if self.bytes.get(1) == Some(&b'[')
                        && self
                            .bytes
                            .get(2)
                            .is_some_and(|b| matches!(b, b'2' | b'3' | b'5' | b'6' | b'7' | b'8'))
                        && self.bytes.get(3) == Some(&b'$')
                    {
                        // rxvt uses '$' as the terminator for these six keys.
                        Some(3)
                    } else {
                        self.bytes
                            .iter()
                            .enumerate()
                            .skip(2)
                            .find(|(_, b)| (0x40_u8..=0x7e).contains(*b))
                            .map(|(i, _)| i)
                    };
                    let Some(at) = final_at else {
                        if self.bytes.len() > MAX_SEQUENCE {
                            self.bytes.clear();
                        }
                        break;
                    };
                    let sequence = self.bytes.drain(..=at).collect::<Vec<_>>();
                    if sequence == b"\x1b[200~" {
                        self.paste = Some(Vec::new());
                    } else if self.response(&sequence) {
                        // Typed display metadata stays out of every editor path.
                    } else if sequence.len() <= MAX_SEQUENCE && !sequence_release(&sequence) {
                        let key = sequence_key(&sequence);
                        out.push(InputEvent::Key { sequence, key });
                    }
                    continue;
                }
                let length = utf8_length(self.bytes[1]);
                if self.bytes.len() < 1 + length {
                    break;
                }
                // Alt+Unicode is one packet, including when fragmented across
                // reads. Unsupported modified text must not leak trailing bytes.
                let length = if std::str::from_utf8(&self.bytes[1..1 + length]).is_ok() {
                    length
                } else {
                    1
                };
                let sequence = self.bytes.drain(..1 + length).collect::<Vec<_>>();
                let key = match sequence[1] {
                    b'\r' | b'\n' => Some(Key::FollowUp),
                    b'b' => Some(Key::WordLeft),
                    b'f' => Some(Key::WordRight),
                    127 | 8 => Some(Key::KillWord),
                    _ => None,
                };
                out.push(InputEvent::Key { sequence, key });
                continue;
            }
            let key = match first {
                1 => Some(Key::Home),
                2 => Some(Key::Left),
                3 => Some(Key::Cancel),
                4 => Some(Key::Eof),
                5 => Some(Key::End),
                6 => Some(Key::Right),
                8 | 127 => Some(Key::Backspace),
                9 => Some(Key::Tab),
                10 | 13 => Some(Key::Enter),
                11 => Some(Key::KillEnd),
                12 => Some(Key::Redraw),
                14 => Some(Key::Down),
                15 => Some(Key::Control('o')),
                16 => Some(Key::Up),
                20 => Some(Key::Control('t')),
                21 => Some(Key::KillStart),
                23 => Some(Key::KillWord),
                25 => Some(Key::Redo),
                26 | 31 => Some(Key::Undo),
                0..=31 => None,
                _ => {
                    let expected = if first < 128 {
                        1
                    } else if first < 0xe0 {
                        2
                    } else if first < 0xf0 {
                        3
                    } else {
                        4
                    };
                    if self.bytes.len() < expected {
                        break;
                    }
                    let (text, length) = match std::str::from_utf8(&self.bytes[..expected]) {
                        Ok(text) => (text.to_owned(), expected),
                        Err(_) => ("�".to_owned(), 1),
                    };
                    self.bytes.drain(..length);
                    // Coalesce pasted/fast ordinary text, avoiding one undo
                    // allocation per byte. A paste marker remains one edit.
                    if let Some(InputEvent::Text(previous)) = out.last_mut() {
                        previous.push_str(&text);
                    } else {
                        out.push(InputEvent::Text(text));
                    }
                    continue;
                }
            };
            self.bytes.remove(0);
            out.push(InputEvent::Key {
                sequence: vec![first],
                key,
            });
        }
        out
    }
    /// Resolve a lone Escape after the frontend's existing ambiguity deadline.
    pub fn expire_escape_event(&mut self) -> Option<InputEvent> {
        if self.expire_osc_prefix() {
            return Some(InputEvent::Key {
                sequence: vec![27, b']'],
                key: None,
            });
        }
        self.expire_escape().map(|key| InputEvent::Key {
            sequence: vec![27],
            key: Some(key),
        })
    }
    pub fn expire_escape(&mut self) -> Option<Key> {
        if self.expire_osc_prefix() {
            return None;
        }
        if self.paste.is_none() && self.osc.is_none() && self.bytes == [27] {
            self.bytes.clear();
            Some(Key::Escape)
        } else {
            None
        }
    }
    fn expire_osc_prefix(&mut self) -> bool {
        let expired = self.osc.as_ref().is_some_and(|osc| osc.len() == 2) && self.bytes.is_empty();
        if expired {
            self.osc = None;
        }
        expired
    }
}

fn sequence_key(bytes: &[u8]) -> Option<Key> {
    if let Some((name, flags)) = crate::keys::legacy_alias(bytes) {
        return match name {
            "up" => Some(Key::Up),
            "down" => Some(Key::Down),
            "left" if flags == 4 => Some(Key::WordLeft),
            "right" if flags == 4 => Some(Key::WordRight),
            "left" => Some(Key::Left),
            "right" => Some(Key::Right),
            "home" => Some(Key::Home),
            "end" => Some(Key::End),
            "delete" => Some(Key::Delete),
            "pageUp" => Some(Key::PageUp),
            "pageDown" => Some(Key::PageDown),
            // Insert and Clear have no default editor action.
            _ => None,
        };
    }
    if let Some(body) = bytes.strip_prefix(b"\x1b[[") {
        return match body {
            b"5~" => Some(Key::PageUp),
            b"6~" => Some(Key::PageDown),
            // Function keys need opt-in physical bindings, with no arrow fallback.
            _ => None,
        };
    }
    let last = *bytes.last()?;
    let body = std::str::from_utf8(&bytes[2..bytes.len() - 1]).ok()?;
    if body.starts_with(['?', '>', '<', '=']) {
        return None;
    }
    if last == b'u'
        && let Some(text) = crate::keys::kitty_text(bytes)?
    {
        return Some(Key::Text(text));
    }
    let parts: Vec<_> = body.split(';').collect();
    let modifier = parts.get(1).copied().unwrap_or("1");
    if modifier.split(':').nth(1) == Some("3") {
        return None;
    } // kitty release
    let modifier: u32 = modifier.split(':').next()?.parse().unwrap_or(1);
    if last == b'u' || (last == b'~' && parts.first() == Some(&"27")) {
        let code: u32 = if last == b'u' {
            parts.first()?.split(':').next()?.parse().ok()?
        } else {
            parts.get(2)?.parse().ok()?
        };
        let flags = modifier.saturating_sub(1);
        return match (code, flags) {
            (13, 0) => Some(Key::Enter),
            (13, 1) => Some(Key::Newline),
            (13, 2) => Some(Key::FollowUp),
            (27, _) => Some(Key::Escape),
            (99, 4) => Some(Key::Cancel),
            (100, 4) => Some(Key::Eof),
            (97, 4) => Some(Key::Home),
            (101, 4) => Some(Key::End),
            (117, 4) => Some(Key::KillStart),
            (107, 4) => Some(Key::KillEnd),
            (119, 4) => Some(Key::KillWord),
            (122, 4) => Some(Key::Undo),
            (121, 4) => Some(Key::Redo),
            (108, 4) => Some(Key::Redraw),
            (116, 4) => Some(Key::Control('t')),
            (111, 4) => Some(Key::Control('o')),
            (127, _) => Some(Key::Backspace),
            (9, _) => Some(Key::Tab),
            (_, 0 | 1) => char::from_u32(code)
                .filter(|c| !c.is_control())
                .map(|c| Key::Text(c.to_string())),
            _ => None,
        };
    }
    match last {
        b'A' => Some(Key::Up),
        b'B' => Some(Key::Down),
        b'C' if modifier == 3 || modifier == 5 => Some(Key::WordRight),
        b'D' if modifier == 3 || modifier == 5 => Some(Key::WordLeft),
        b'C' => Some(Key::Right),
        b'D' => Some(Key::Left),
        b'H' => Some(Key::Home),
        b'F' => Some(Key::End),
        b'~' => match parts[0] {
            "1" | "7" => Some(Key::Home),
            "4" | "8" => Some(Key::End),
            "3" => Some(Key::Delete),
            "5" => Some(Key::PageUp),
            "6" => Some(Key::PageDown),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn fragmented_terminal_reports_are_metadata_and_never_editor_text() {
        use crate::{Rgb, TerminalResponse, TerminalScheme};
        let bytes = b"draft\x1b]11;rgb:ffff/0000/8080\x1b\\\x1b[?997;2ntail";
        for split in 0..=bytes.len() {
            let mut input = super::Input::default();
            let mut events = input.feed_events(&bytes[..split]);
            events.extend(input.feed_events(&bytes[split..]));
            let text = events
                .into_iter()
                .map(|event| match event {
                    super::InputEvent::Text(text) => text,
                    _ => panic!("Report became a key or paste"),
                })
                .collect::<String>();
            assert_eq!(text, "drafttail");
            assert_eq!(
                input.take_terminal_responses(),
                [
                    Some(TerminalResponse::Background(Rgb::new(255, 0, 128))),
                    Some(TerminalResponse::Scheme(TerminalScheme::Light))
                ]
            );
            assert_eq!(input.take_terminal_responses(), [None, None]);
        }
        let mut input = super::Input::default();
        assert!(input.feed_events(b"\x1b]11;#ffffff\x1b").is_empty());
        assert_eq!(input.expire_escape_event(), None);
        assert!(input.feed_events(b"\\").is_empty());
        input.clear();
        assert_eq!(input.take_terminal_responses(), [None, None]);
        assert_eq!(
            input.feed(b"normal"),
            vec![super::Key::Text("normal".into())]
        );
        assert!(input.feed_events(b"\x1b]").is_empty());
        assert_eq!(
            input.expire_escape_event(),
            Some(super::InputEvent::Key {
                sequence: b"\x1b]".to_vec(),
                key: None
            })
        );
        assert_eq!(
            input.feed_events(b"\x1b]text"),
            vec![
                super::InputEvent::Key {
                    sequence: b"\x1b]".to_vec(),
                    key: None
                },
                super::InputEvent::Text("text".into())
            ]
        );
    }

    #[test]
    fn pasted_reports_stay_literal_and_control_strings_keep_bounded_storage() {
        use super::{Input, InputEvent, MAX_SEQUENCE};
        let payload = b"\x1b]11;rgb:ffff/ffff/ffff\x07\x1b[?997;2n";
        let mut input = Input::default();
        let mut bytes = b"\x1b[200~".to_vec();
        bytes.extend_from_slice(payload);
        bytes.extend_from_slice(b"\x1b[201~");
        assert_eq!(
            input.feed_events(&bytes),
            vec![InputEvent::Paste(
                String::from_utf8(payload.to_vec()).unwrap()
            )]
        );
        assert_eq!(input.take_terminal_responses(), [None, None]);
        assert!(input.feed_events(b"\x1b]0;").is_empty());
        assert!(input.feed_events(&[b'x'; MAX_SEQUENCE * 3]).is_empty());
        assert!(input.osc.as_ref().unwrap().len() <= MAX_SEQUENCE);
        assert_eq!(
            input.feed_events(b"\x1b\\typed"),
            vec![InputEvent::Text("typed".into())]
        );
        assert_eq!(input.take_terminal_responses(), [None, None]);
    }
    use super::*;

    fn packet(sequence: &[u8], key: Option<Key>) -> InputEvent {
        InputEvent::Key {
            sequence: sequence.to_vec(),
            key,
        }
    }

    #[test]
    fn physical_aliases_remain_distinct_with_the_same_semantic_fallback() {
        let cases = [
            (b"\x01".as_slice(), Some(Key::Home)),
            (b"\x1b[H", Some(Key::Home)),
            (b"\x1bOH", Some(Key::Home)),
            (b"\x1b[97;5u", Some(Key::Home)),
            (b"\x1b[1;3D", Some(Key::WordLeft)),
            (b"\x1b[1;5D", Some(Key::WordLeft)),
            (b"\x12", None),
            (b"\x1bOP", None),
            (b"\x1b[15~", None),
        ];
        for (sequence, key) in cases {
            assert_eq!(
                Input::default().feed_events(sequence),
                vec![packet(sequence, key)]
            );
        }
    }

    #[test]
    fn packets_survive_every_fragment_boundary_and_release_is_omitted() {
        let sequences = [
            b"\x1b[13;2u".as_slice(),
            b"\x1b[27;3;13~",
            b"\x1b[1;5D",
            b"\x1bOP",
            b"\x1b\xc3\xa9",
            b"\x1b\xe7\x95\x8c",
            b"\x1b\xf0\x9f\x98\x80",
            b"\x1b[97;5:2u",
            b"\x1b[97;5:3u",
        ];
        for sequence in sequences {
            let expected = Input::default().feed_events(sequence);
            for at in 0..=sequence.len() {
                let mut input = Input::default();
                let mut actual = input.feed_events(&sequence[..at]);
                actual.extend(input.feed_events(&sequence[at..]));
                assert_eq!(actual, expected, "sequence {sequence:?}, split {at}");
                assert_eq!(
                    input.feed_events(b"ok"),
                    vec![InputEvent::Text("ok".into())]
                );
            }
        }
        assert_eq!(
            Input::default().feed_events(b"\x1b[97;5:2u"),
            vec![packet(b"\x1b[97;5:2u", Some(Key::Home))]
        );
        assert!(Input::default().feed_events(b"\x1b[97;5:3u").is_empty());
    }

    #[test]
    fn legacy_text_batching_is_preserved_across_unbound_packets() {
        let bytes = "ab界\x12cd\x1bOPef\x1bégh".as_bytes();
        assert_eq!(
            Input::default().feed(bytes),
            vec![Key::Text("ab界cdefgh".into())]
        );
        let events = Input::default().feed_events(bytes);
        assert_eq!(
            events,
            vec![
                InputEvent::Text("ab界".into()),
                packet(b"\x12", None),
                InputEvent::Text("cd".into()),
                packet(b"\x1bOP", None),
                InputEvent::Text("ef".into()),
                packet("\x1bé".as_bytes(), None),
                InputEvent::Text("gh".into()),
            ]
        );
    }

    #[test]
    fn paste_keeps_command_and_control_bytes_literal_at_every_split() {
        let bytes = b"\x1b[200~/quit\r\n\x03\x01\x1bOP\x1b[97;5u\x1b[201~\x12";
        for at in 0..=bytes.len() {
            let mut input = Input::default();
            let mut events = input.feed_events(&bytes[..at]);
            events.extend(input.feed_events(&bytes[at..]));
            assert_eq!(
                events,
                vec![
                    InputEvent::Paste("/quit\n\x03\x01\x1bOP\x1b[97;5u".into()),
                    packet(b"\x12", None),
                ],
                "split {at}"
            );
        }
    }

    #[test]
    fn escape_expiry_and_clear_do_not_replay_partial_packets_or_paste() {
        let mut input = Input::default();
        assert!(input.feed_events(b"\x1b").is_empty());
        assert_eq!(
            input.expire_escape_event(),
            Some(packet(b"\x1b", Some(Key::Escape)))
        );
        assert_eq!(input.expire_escape_event(), None);
        for bytes in [b"\x1b[".as_slice(), b"\x1b\xe7", b"\x1b[200~\x1b"] {
            assert!(input.feed_events(bytes).is_empty());
            assert_eq!(input.expire_escape_event(), None);
            input.clear();
            assert_eq!(
                input.feed_events(b"typed"),
                vec![InputEvent::Text("typed".into())]
            );
        }
    }

    #[test]
    fn oversized_packets_and_paste_are_discarded_before_the_next_event() {
        let mut input = Input::default();
        let oversized = format!("\x1b[{}D", "1".repeat(MAX_SEQUENCE));
        assert!(input.feed_events(oversized.as_bytes()).is_empty());
        let partial = format!("\x1b[{}", "1".repeat(MAX_SEQUENCE));
        assert!(input.feed_events(partial.as_bytes()).is_empty());
        assert_eq!(
            input.feed_events(b"ok"),
            vec![InputEvent::Text("ok".into())]
        );
        assert!(input.feed_events(b"\x1b[200~").is_empty());
        for _ in 0..=MAX_INPUT / 4096 {
            assert!(input.feed_events(&[b'x'; 4096]).is_empty());
        }
        assert_eq!(
            input.feed_events(b"/quit\x1b[201~\x01"),
            vec![packet(b"\x01", Some(Key::Home))]
        );
    }
}
