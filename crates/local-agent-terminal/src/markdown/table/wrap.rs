//! Pi's word-token wrapping applied to native styled spans, without ANSI parsing.
use super::{cjk::CJK_RANGES, word_space};
use crate::markdown::{Line, MAX_ROWS, Style};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

fn cjk(text: &str) -> bool {
    text.chars().any(|c| {
        let code = c as u32;
        let at = CJK_RANGES.partition_point(|(start, _)| *start <= code);
        at > 0 && code <= CJK_RANGES[at - 1].1
    })
}

fn trim_end(line: &mut Line) {
    while let Some(span) = line.0.last_mut() {
        let end = span.text.trim_end_matches(word_space).len();
        span.text.truncate(end);
        if !span.text.is_empty() {
            break;
        }
        line.0.pop();
    }
}

struct Styles<'a> {
    line: &'a Line,
    at: usize,
    end: usize,
}
impl Styles<'_> {
    fn get(&mut self, from: usize, to: usize) -> Style {
        while from >= self.end && self.at + 1 < self.line.0.len() {
            self.at += 1;
            self.end += self.line.0[self.at].text.len();
        }
        let mut style = self
            .line
            .0
            .get(self.at)
            .map_or(Style::default(), |s| s.style);
        while to > self.end && self.at + 1 < self.line.0.len() {
            self.at += 1;
            self.end += self.line.0[self.at].text.len();
            style = style.with(self.line.0[self.at].style);
        }
        style
    }
    fn append(&mut self, output: &mut Line, text: &str, base: usize) {
        for (from, glyph) in text.grapheme_indices(true) {
            output.push(glyph, self.get(base + from, base + from + glyph.len()));
        }
    }
}

pub(super) fn wrap(line: &Line, width: usize) -> Option<Vec<Line>> {
    let width = width.max(1);
    let plain = line.plain();
    let mut styles = Styles {
        line,
        at: 0,
        end: line.0.first().map_or(0, |s| s.text.len()),
    };
    let mut rows = Vec::new();
    let mut base = 0;
    for input in plain.split('\n') {
        if input.width() <= width {
            let mut row = Line::default();
            styles.append(&mut row, input, base);
            rows.push(row);
            base += input.len() + 1;
            if rows.len() > MAX_ROWS {
                return None;
            }
            continue;
        }
        let mut current = Line::default();
        let mut columns = 0;
        let mut glyphs = input.grapheme_indices(true).peekable();
        while let Some((start, first)) = glyphs.next() {
            let mut end = start + first.len();
            if !cjk(first) {
                while let Some(&(from, next)) = glyphs.peek() {
                    if cjk(next) || (next == " ") != (first == " ") {
                        break;
                    }
                    end = from + next.len();
                    glyphs.next();
                }
            }
            let token = &input[start..end];
            let token_width = token.width();
            let whitespace = token.chars().all(word_space);
            if token_width > width && !whitespace {
                if !current.0.is_empty() {
                    trim_end(&mut current);
                    rows.push(std::mem::take(&mut current));
                }
                columns = 0;
                for (from, glyph) in token.grapheme_indices(true) {
                    let cells = glyph.width();
                    if columns + cells > width && !current.0.is_empty() {
                        trim_end(&mut current);
                        rows.push(std::mem::take(&mut current));
                        columns = 0;
                    }
                    let style = styles.get(base + start + from, base + start + from + glyph.len());
                    if cells <= width {
                        current.push(glyph, style);
                        columns += cells;
                    } else {
                        // Preserve the frontend's bounded-width fallback for a
                        // grapheme wider than the entire available column.
                        current.push("?", style);
                        columns += 1;
                    }
                    if rows.len() > MAX_ROWS {
                        return None;
                    }
                }
            } else if columns + token_width > width && columns > 0 {
                trim_end(&mut current);
                rows.push(std::mem::take(&mut current));
                columns = 0;
                if !whitespace {
                    styles.append(&mut current, token, base + start);
                    columns = token_width;
                }
            } else {
                styles.append(&mut current, token, base + start);
                columns += token_width;
            }
            if rows.len() > MAX_ROWS {
                return None;
            }
        }
        if !current.0.is_empty() {
            trim_end(&mut current);
            rows.push(current);
        }
        base += input.len() + 1;
        if rows.len() > MAX_ROWS {
            return None;
        }
    }
    if rows.is_empty() {
        rows.push(Line::default());
    }
    Some(rows)
}
