//! Bounded, display-only numbered diffs, following pinned Pi renderDiff.
//! Pi MIT / jsdiff BSD-3-Clause notices: LICENSES/{Pi-MIT,jsdiff-BSD-3-Clause}.txt.
use crate::{Foreground, SyntaxColors, Theme, editor};
use std::{fmt, ops::Range};
use unicode_segmentation::UnicodeSegmentation;
#[cfg(test)]
mod tests;
mod words;

/// A complete input is refused when a limit is exceeded; no partial diff is returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    Input,
    Lines,
    Words,
    Work,
    Expanded,
    Invariant,
}
impl fmt::Display for Limit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Numbered diff exceeds its {self:?} limit")
    }
}
impl std::error::Error for Limit {}

struct Budget {
    work: usize,
    expanded: usize,
}
impl Budget {
    fn charge(&mut self, amount: usize) -> Result<(), Limit> {
        self.work = self.work.checked_sub(amount).ok_or(Limit::Work)?;
        Ok(())
    }
    fn text(&mut self, amount: usize) -> Result<(), Limit> {
        self.expanded = self.expanded.checked_sub(amount).ok_or(Limit::Expanded)?;
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Context,
    Removed,
    Added,
}

/// Sanitized display text and complete-grapheme inverse spans; no file identity or authority.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    text: String,
    kind: Kind,
    changes: Vec<Range<usize>>,
}
impl Line {
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn kind(&self) -> Kind {
        self.kind
    }
    pub fn changes(&self) -> &[Range<usize>] {
        &self.changes
    }
    fn append(&mut self, text: &str, changed: bool, budget: &mut Budget) -> Result<(), Limit> {
        let text = editor::safe(text);
        budget.text(text.len())?;
        let start = self.text.len();
        self.text.push_str(&text);
        if changed && start < self.text.len() {
            self.changes.push(start..self.text.len());
        }
        Ok(())
    }
    fn graphemes(&mut self) {
        let mut result = Vec::<Range<usize>>::new();
        let mut at = 0;
        for (start, g) in self.text.grapheme_indices(true) {
            let end = start + g.len();
            while at < self.changes.len() && self.changes[at].end <= start {
                at += 1;
            }
            if self.changes.get(at).is_some_and(|range| range.start < end) {
                if let Some(last) = result.last_mut().filter(|last| last.end == start) {
                    last.end = end;
                } else {
                    result.push(start..end);
                }
            }
        }
        self.changes = result;
    }
}

/// An immutable complete display snapshot. Parsing never reads files or executes actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diff {
    lines: Vec<Line>,
}
#[derive(Clone, Copy)]
struct Parsed<'a> {
    prefix: char,
    number: &'a str,
    content: &'a str,
}
fn parsed(line: &str) -> Option<Parsed<'_>> {
    let prefix = line.chars().next()?;
    if !matches!(prefix, '+' | '-') && !words::space(prefix) {
        return None;
    }
    let rest = &line[prefix.len_utf8()..];
    // Match the original greedy (whitespace* digits*) whitespace content form,
    // including its fallback where leading whitespace serves as the separator.
    let ws = rest.len() - rest.trim_start_matches(words::space).len();
    let mut digits = ws;
    while rest.as_bytes().get(digits).is_some_and(u8::is_ascii_digit) {
        digits += 1;
    }
    let split = if rest[digits..].chars().next().is_some_and(words::space) {
        digits
    } else if ws > 0 {
        rest[..ws].char_indices().next_back()?.0
    } else {
        return None;
    };
    let separator = rest[split..].chars().next()?;
    let content = &rest[split + separator.len_utf8()..];
    if content.contains(['\r', '\u{2028}', '\u{2029}']) {
        return None;
    }
    Some(Parsed {
        prefix,
        number: &rest[..split],
        content,
    })
}
fn line(kind: Kind) -> Line {
    Line {
        text: String::new(),
        kind,
        changes: Vec::new(),
    }
}
fn ordinary(parsed: Parsed<'_>, budget: &mut Budget) -> Result<Line, Limit> {
    let kind = match parsed.prefix {
        '-' => Kind::Removed,
        '+' => Kind::Added,
        _ => Kind::Context,
    };
    let prefix = match kind {
        Kind::Removed => '-',
        Kind::Added => '+',
        Kind::Context => ' ',
    };
    let mut row = line(kind);
    row.append(
        &format!(
            "{prefix}{} {}",
            parsed.number,
            parsed.content.replace('\t', "   ")
        ),
        false,
        budget,
    )?;
    Ok(row)
}
fn pair(old: Parsed<'_>, new: Parsed<'_>, budget: &mut Budget) -> Result<(Line, Line), Limit> {
    let mut removed = line(Kind::Removed);
    let mut added = line(Kind::Added);
    removed.append(&format!("-{} ", old.number), false, budget)?;
    added.append(&format!("+{} ", new.number), false, budget)?;
    let old = old.content.replace('\t', "   ");
    let new = new.content.replace('\t', "   ");
    let mut first_removed = true;
    let mut first_added = true;
    for change in words::compare(&old, &new, budget)? {
        let (row, first) = match change.kind {
            words::Kind::Remove => (&mut removed, &mut first_removed),
            words::Kind::Add => (&mut added, &mut first_added),
            words::Kind::Keep => {
                removed.append(&change.text, false, budget)?;
                added.append(&change.text, false, budget)?;
                continue;
            }
        };
        let text = if *first {
            *first = false;
            let body = change.text.trim_start_matches(words::space);
            let leading = &change.text[..change.text.len() - body.len()];
            row.append(leading, false, budget)?;
            body
        } else {
            &change.text
        };
        row.append(text, true, budget)?;
    }
    removed.graphemes();
    added.graphemes();
    Ok((removed, added))
}
impl Diff {
    /// Parse at most 32 KiB / 256 rows. A compared row allows at most 512 word
    /// tokens; the complete parse has 131,072 comparison-work units and 256 KiB
    /// expanded-text budgets. Tabs in parsed content follow Pi's three spaces.
    /// Default word comparison can normalize whitespace in unchanged segments,
    /// including the removed row. Keep the original source for exact evidence.
    ///
    /// ```
    /// use local_agent_terminal::{diff::Diff, Theme};
    /// let diff = Diff::parse("-1 old name\n+1 new name")?;
    /// assert_eq!(diff.render(80, false, &Theme::Terminal), ["-1 old name", "+1 new name"]);
    /// # Ok::<(), local_agent_terminal::diff::Limit>(())
    /// ```
    pub fn parse(source: &str) -> Result<Self, Limit> {
        if source.len() > 32 * 1024 {
            return Err(Limit::Input);
        }
        let input = source.split('\n').collect::<Vec<_>>();
        if input.len() > 256 {
            return Err(Limit::Lines);
        }
        let mut budget = Budget {
            work: 128 * 1024,
            expanded: 256 * 1024,
        };
        let mut lines = Vec::new();
        let mut at = 0;
        while at < input.len() {
            let Some(row) = parsed(input[at]) else {
                let mut row = line(Kind::Context);
                row.append(input[at], false, &mut budget)?;
                lines.push(row);
                at += 1;
                continue;
            };
            if row.prefix != '-' {
                lines.push(ordinary(row, &mut budget)?);
                at += 1;
                continue;
            }
            let begin = at;
            while at < input.len() && parsed(input[at]).is_some_and(|row| row.prefix == '-') {
                at += 1;
            }
            let added_at = at;
            while at < input.len() && parsed(input[at]).is_some_and(|row| row.prefix == '+') {
                at += 1;
            }
            if added_at - begin == 1 && at - added_at == 1 {
                let (removed, added) = pair(
                    parsed(input[begin]).ok_or(Limit::Invariant)?,
                    parsed(input[added_at]).ok_or(Limit::Invariant)?,
                    &mut budget,
                )?;
                lines.extend([removed, added]);
            } else {
                for text in &input[begin..at] {
                    lines.push(ordinary(
                        parsed(text).ok_or(Limit::Invariant)?,
                        &mut budget,
                    )?);
                }
            }
        }
        Ok(Self { lines })
    }
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }
    /// Render sanitized rows with whole-grapheme wrapping. `color` is selected
    /// by the trusted frontend, which owns NO_COLOR and terminal policy.
    pub fn render(&self, width: usize, color: bool, theme: &Theme) -> Vec<String> {
        let mut result = Vec::new();
        for line in &self.lines {
            let foreground = match line.kind {
                Kind::Context => Foreground::ToolDiffContext,
                Kind::Removed => Foreground::ToolDiffRemoved,
                Kind::Added => Foreground::ToolDiffAdded,
            };
            let codes = match theme {
                Theme::Colors(colors) => colors.foreground_sgr(foreground).to_owned(),
                other => {
                    let syntax = match other {
                        Theme::Light => SyntaxColors::LIGHT,
                        Theme::Custom(palette) => palette.syntax_colors(),
                        _ => SyntaxColors::DARK,
                    };
                    match (other, line.kind) {
                        (Theme::Terminal, Kind::Context) => "\x1b[90m".into(),
                        (Theme::Terminal, Kind::Removed) => "\x1b[31m".into(),
                        (Theme::Terminal, Kind::Added) => "\x1b[32m".into(),
                        (_, kind) => {
                            let c = match kind {
                                Kind::Context => syntax.comment,
                                Kind::Removed => syntax.deletion,
                                Kind::Added => syntax.addition,
                            };
                            format!("\x1b[38;2;{};{};{}m", c.red, c.green, c.blue)
                        }
                    }
                }
            };
            let mut column = 0;
            let width = width.max(1);
            let mut changed = false;
            let mut output = String::new();
            let mut index = 0;
            if color {
                output.push_str(theme.base_sgr());
                output.push_str(&codes);
            }
            for (at, g) in line.text.grapheme_indices(true) {
                use unicode_width::UnicodeWidthStr;
                let size = g.width();
                if column + size > width {
                    if color {
                        output.push_str(theme.base_sgr());
                    }
                    result.push(output);
                    output = String::new();
                    column = 0;
                    changed = false;
                    if color {
                        output.push_str(theme.base_sgr());
                        output.push_str(&codes);
                    }
                }
                while index < line.changes.len() && line.changes[index].end <= at {
                    index += 1;
                }
                let inverse = line
                    .changes
                    .get(index)
                    .is_some_and(|range| range.start <= at);
                if color && inverse != changed {
                    output.push_str(if inverse { "\x1b[7m" } else { "\x1b[27m" });
                    changed = inverse;
                }
                if size <= width {
                    output.push_str(g);
                    column += size;
                } else {
                    output.push('?');
                    column += 1;
                }
            }
            if color {
                output.push_str(theme.base_sgr());
            }
            result.push(output);
        }
        result
    }
}
