//! Bounded UTF-8 input and grapheme editing, ported from the Pi editor/keys
//! behavior used by Photosorter. See NOTICE.md and LICENSES/ for source attribution.
use std::collections::VecDeque;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

pub const MAX_INPUT: usize = 1024 * 1024;

pub fn safe(text: &str) -> String {
    let mut result = String::new();
    for ch in text.chars() {
        if ch == '\n' {
            result.push(ch);
        } else if ch == '\t' {
            result.push_str("    ");
        } else if ch.is_control() || matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        {
            result.extend(ch.escape_default());
        } else {
            result.push(ch);
        }
    }
    result
}

pub use crate::input::{Input, InputEvent, Key};

#[derive(Default)]
/// Editable frontend state. `cursor` is a UTF-8 byte offset at an extended
/// grapheme boundary in `text`; hosts writing these public fields must preserve
/// that invariant. `set` moves it to the end, without imposing an input bound.
/// `insert` and `replace` enforce `MAX_INPUT` for their resulting text.
/// Word movement and deletion retain complete extended graphemes even when
/// Unicode word boundaries fall inside a cluster.
/// Line navigation recognizes LF and CRLF without rewriting restored bytes.
/// End and line deletion stop before the complete line separator; Delete or
/// Backspace crosses a CRLF pair as one grapheme.
///
/// Hosts may refresh `history` between edits. Navigation tolerates a shortened
/// list, and Down after its last entry restores the original unsent draft and
/// cursor. Dedicated history actions browse entries from any line; Up/Down
/// retain their line-navigation behavior.
/// Empty history makes history navigation a no-op. Hosts bound loaded history;
/// `submit` bounds the history it retains, without changing a saved journal.
///
/// ```
/// use local_agent_terminal::editor::{Editor, Key};
/// let mut editor = Editor::default();
/// editor.history = vec!["first".into(), "second".into(), "third".into()];
/// editor.set("unsent draft".into());
/// editor.edit(Key::Up);
/// editor.history.truncate(1);
/// editor.edit(Key::Up);
/// assert_eq!(editor.text, "first");
/// editor.edit(Key::Down);
/// assert_eq!(editor.text, "unsent draft");
/// ```
pub struct Editor {
    pub text: String,
    pub cursor: usize,
    undo: VecDeque<(String, usize)>,
    redo: VecDeque<(String, usize)>,
    pub history: Vec<String>,
    history_at: Option<usize>,
    draft: (String, usize),
}
impl Editor {
    fn snapshot(&mut self) {
        // Bound history by bytes, not just edit count (large pasted prompts).
        while self.undo.len() >= 100
            || self.undo.iter().map(|s| s.0.len()).sum::<usize>() + self.text.len() > 4 * MAX_INPUT
        {
            if self.undo.pop_front().is_none() {
                break;
            }
        }
        self.undo.push_back((self.text.clone(), self.cursor));
        self.redo.clear();
    }
    pub fn set(&mut self, text: String) {
        self.text = text;
        self.cursor = self.text.len();
    }
    /// Replace a draft as one undoable edit, with the cursor at its end.
    /// Oversized replacements leave the draft and undo history untouched.
    pub fn replace(&mut self, text: &str) {
        if text.len() > MAX_INPUT || self.text == text {
            return;
        }
        self.snapshot();
        self.set(text.to_owned());
    }
    /// Empty input leaves the draft, cursor, undo and redo history untouched.
    pub fn insert(&mut self, text: &str) {
        if text.is_empty() || self.text.len() + text.len() > MAX_INPUT {
            return;
        }
        self.snapshot();
        self.text.insert_str(self.cursor, text);
        self.cursor += text.len();
        self.snap_forward();
    }
    fn snap_forward(&mut self) {
        // Editing can join the surrounding combining marks into a cluster.
        // Find its boundary once, including very long combining sequences.
        if self.cursor < self.text.len() {
            self.cursor = self
                .text
                .grapheme_indices(true)
                .map(|(i, _)| i)
                .find(|i| *i >= self.cursor)
                .unwrap_or(self.text.len());
        }
    }
    fn previous(&self) -> usize {
        self.text[..self.cursor]
            .grapheme_indices(true)
            .next_back()
            .map_or(0, |(i, _)| i)
    }
    fn next(&self) -> usize {
        self.cursor
            + self.text[self.cursor..]
                .graphemes(true)
                .next()
                .map_or(0, str::len)
    }
    fn line_start(&self) -> usize {
        self.text[..self.cursor].rfind('\n').map_or(0, |i| i + 1)
    }
    fn line_content_end(&self, end: usize) -> usize {
        if end > 0
            && self.text.as_bytes().get(end) == Some(&b'\n')
            && self.text.as_bytes()[end - 1] == b'\r'
        {
            end - 1
        } else {
            end
        }
    }
    fn line_end(&self) -> usize {
        self.line_content_end(
            self.cursor
                + self.text[self.cursor..]
                    .find('\n')
                    .unwrap_or(self.text.len() - self.cursor),
        )
    }
    fn erase(&mut self, start: usize, end: usize) {
        if start == end {
            return;
        }
        self.snapshot();
        self.text.replace_range(start..end, "");
        self.cursor = start;
        self.snap_forward();
    }
    fn word_left(&self) -> usize {
        let mut at = self.cursor;
        for (i, word) in self.text[..self.cursor].split_word_bound_indices().rev() {
            at = i;
            if !word.chars().all(char::is_whitespace) {
                break;
            }
        }
        // Word segmentation can split a Prepend cluster. Round a leftward
        // destination back to a boundary in the complete original text.
        self.text
            .grapheme_indices(true)
            .map(|(index, _)| index)
            .take_while(|index| *index <= at)
            .last()
            .unwrap_or(0)
    }
    fn history(&mut self, up: bool) {
        if self.history.is_empty() {
            return;
        }
        let at = match (up, self.history_at) {
            (true, None) => {
                self.draft = (self.text.clone(), self.cursor);
                self.history.len() - 1
            }
            (true, Some(i)) => i.saturating_sub(1),
            (false, Some(i)) if i + 1 < self.history.len() => i + 1,
            (false, Some(_)) => {
                (self.text, self.cursor) = std::mem::take(&mut self.draft);
                self.history_at = None;
                return;
            }
            _ => return,
        };
        // Hosts can refresh the public history while it is selected.
        // A prior index may then exceed the new nonempty list.
        let at = at.min(self.history.len() - 1);
        self.set(self.history[at].clone());
        self.history_at = Some(at);
    }
    fn vertical(&mut self, up: bool) {
        let start = self.line_start();
        let end = self.line_end();
        if (up && start == 0) || (!up && end == self.text.len()) {
            self.history(up);
            return;
        }
        let column = safe(&self.text[start..self.cursor]).width();
        let (from, to) = if up {
            let to = self.line_content_end(start - 1);
            (self.text[..to].rfind('\n').map_or(0, |i| i + 1), to)
        } else {
            let from = end
                + if self.text.as_bytes()[end] == b'\r' {
                    2
                } else {
                    1
                };
            (
                from,
                self.line_content_end(
                    from + self.text[from..]
                        .find('\n')
                        .unwrap_or(self.text.len() - from),
                ),
            )
        };
        let mut width = 0;
        self.cursor = from;
        for grapheme in self.text[from..to].graphemes(true) {
            width += safe(grapheme).width();
            if width > column {
                break;
            }
            self.cursor += grapheme.len();
        }
    }
    pub fn edit(&mut self, key: Key) {
        match key {
            Key::Text(text) | Key::Paste(text) => self.insert(&text),
            Key::Newline => self.insert("\n"),
            Key::Left => self.cursor = self.previous(),
            Key::Right => self.cursor = self.next(),
            Key::WordLeft => self.cursor = self.word_left(),
            Key::WordRight => {
                let mut end = self.cursor;
                for word in self.text[self.cursor..].split_word_bounds() {
                    end += word.len();
                    if !word.chars().all(char::is_whitespace) {
                        break;
                    }
                }
                self.cursor = end;
                self.snap_forward();
            }
            Key::Home => self.cursor = self.line_start(),
            Key::End => self.cursor = self.line_end(),
            Key::Backspace => self.erase(self.previous(), self.cursor),
            Key::Delete => self.erase(self.cursor, self.next()),
            Key::KillWord => self.erase(self.word_left(), self.cursor),
            Key::KillStart => self.erase(self.line_start(), self.cursor),
            Key::KillEnd => self.erase(self.cursor, self.line_end()),
            Key::Up => self.vertical(true),
            Key::Down => self.vertical(false),
            Key::HistoryPrevious => self.history(true),
            Key::HistoryNext => self.history(false),
            Key::Undo => {
                if let Some(state) = self.undo.pop_back() {
                    self.redo.push_back((self.text.clone(), self.cursor));
                    (self.text, self.cursor) = state;
                }
            }
            Key::Redo => {
                if let Some(state) = self.redo.pop_back() {
                    self.undo.push_back((self.text.clone(), self.cursor));
                    (self.text, self.cursor) = state;
                }
            }
            _ => {}
        }
    }
    pub fn submit(&mut self) -> String {
        let text = std::mem::take(&mut self.text);
        self.cursor = 0;
        self.history_at = None;
        self.draft = Default::default();
        self.undo.clear();
        self.redo.clear();
        if !text.trim().is_empty() && self.history.last() != Some(&text) {
            self.history.push(text.clone());
        }
        while self.history.len() > 500
            || self.history.iter().map(String::len).sum::<usize>() > 4 * MAX_INPUT
        {
            self.history.remove(0);
        }
        text
    }
}

/// Wrap only sanitized text. Leave one column unused so terminal autowrap
/// cannot move the cursor off the last row while a frame is being painted.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines = vec![String::new()];
    let mut column = 0;
    for g in text.graphemes(true) {
        if g == "\n" {
            lines.push(String::new());
            column = 0;
            continue;
        }
        let w = g.width();
        if column + w > width && !lines.last().unwrap().is_empty() {
            lines.push(String::new());
            column = 0;
        }
        if w <= width {
            lines.last_mut().unwrap().push_str(g);
            column += w;
        } else {
            lines.last_mut().unwrap().push('?');
            column += 1;
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn control_o_is_a_frontend_key_without_editing_drafts_or_promoting_paste() {
        let mut input = Input::default();
        let mut keys = Vec::new();
        for byte in b"\x0f\x1b[111;5u\x1b[27;5;111~\x1b[111;5:3u\x1b[200~\x0f\x1b[201~" {
            keys.extend(input.feed(&[*byte]));
        }
        assert_eq!(
            keys,
            [
                Key::Control('o'),
                Key::Control('o'),
                Key::Control('o'),
                Key::Paste("\x0f".into())
            ]
        );
        let mut editor = Editor::default();
        editor.insert("unsent draft");
        editor.edit(Key::Control('o'));
        assert_eq!(editor.text, "unsent draft");
        editor.edit(Key::Undo);
        assert!(editor.text.is_empty());
    }
    #[test]
    fn draft_replacement_is_one_undoable_bounded_edit() {
        let mut editor = Editor::default();
        editor.set("/export ./quo".into());
        editor.replace("/export \"./quoted 界.jsonl\"");
        assert_eq!(editor.cursor, editor.text.len());
        editor.edit(Key::Undo);
        assert_eq!(editor.text, "/export ./quo");
        editor.edit(Key::Redo);
        assert_eq!(editor.text, "/export \"./quoted 界.jsonl\"");
        editor.replace(&"x".repeat(MAX_INPUT + 1));
        editor.replace("/export \"./quoted 界.jsonl\"");
        editor.edit(Key::Undo);
        assert_eq!(editor.text, "/export ./quo");
    }
    #[test]
    fn control_t_is_a_frontend_key_in_legacy_and_enhanced_protocols_but_not_paste() {
        let mut input = Input::default();
        let mut keys = Vec::new();
        for byte in b"\x14\x1b[116;5u\x1b[27;5;116~\x1b[116;5:3u\x1b[200~\x14/settings hide-thinking true\x1b[201~\x0e" {
            keys.extend(input.feed(&[*byte]));
        }
        assert_eq!(
            keys,
            vec![
                Key::Control('t'),
                Key::Control('t'),
                Key::Control('t'),
                Key::Paste("\x14/settings hide-thinking true".into()),
                Key::Down,
            ]
        );
        let mut editor = Editor::default();
        editor.insert("unsent text");
        editor.edit(Key::Control('t'));
        assert_eq!(editor.text, "unsent text");
    }
    #[test]
    fn fragmented_unicode_paste_and_keyboard_protocols() {
        let mut input = Input::default();
        let mut keys = Vec::new();
        for b in "界\u{301}\x1b[200~/quit\n\x03\x1b[201~\x1b[13;2u\x1b[13;3u\x1b[99;5:3u".bytes() {
            keys.extend(input.feed(&[b]));
        }
        assert_eq!(
            keys,
            vec![
                Key::Text("界".into()),
                Key::Text("\u{301}".into()),
                Key::Paste("/quit\n\x03".into()),
                Key::Newline,
                Key::FollowUp
            ]
        );
        assert!(input.feed(b"\x1b").is_empty());
        assert_eq!(input.expire_escape(), Some(Key::Escape));
        assert_eq!(input.feed(b"\x1b[27;2;13~"), vec![Key::Newline]);
    }
    #[test]
    fn editing_graphemes_history_undo_and_columns() {
        let mut e = Editor::default();
        e.insert("e\u{301}👩‍💻界");
        e.edit(Key::Left);
        e.edit(Key::Backspace);
        assert_eq!(e.text, "e\u{301}界");
        e.edit(Key::Undo);
        assert_eq!(e.text, "e\u{301}👩‍💻界");
        e.edit(Key::Redo);
        assert_eq!(e.text, "e\u{301}界");
        e.submit();
        e.insert("draft");
        e.edit(Key::Up);
        assert_eq!(e.text, "e\u{301}界");
        e.edit(Key::Down);
        assert_eq!(e.text, "draft");
        e.set("界a\n1234".into());
        e.cursor = 4;
        e.edit(Key::Down);
        assert_eq!(e.cursor, 8);
        assert_eq!(wrap("界a👩‍💻", 3), vec!["界a", "👩‍💻"]);
        assert_eq!(safe("\x1b[2J\u{202e}x"), "\\u{1b}[2J\\u{202e}x");
        e.set("a\n\u{301}".into());
        e.cursor = 1;
        e.edit(Key::Delete);
        assert_eq!(e.text, "a\u{301}");
        assert_eq!(e.cursor, e.text.len());
        e.edit(Key::Backspace);
        assert!(e.text.is_empty());
    }
    #[test]
    fn overlarge_paste_is_discarded_without_command_execution() {
        let mut i = Input::default();
        i.feed(b"\x1b[200~");
        for _ in 0..260 {
            assert!(i.feed(&vec![b'x'; 4096]).is_empty());
        }
        assert_eq!(i.feed(b"\n/quit\x1b[201~ok"), vec![Key::Text("ok".into())]);
    }
}
