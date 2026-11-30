//! Literal search of an entire rendered document, independent of any viewport.
//! Corpus/segment behavior follows Pi 0.85.1 alt-screen-search.ts and utils.ts.
//! Retain LICENSES/Pi-MIT.txt, Pi-reference.json and Unicode-search-reference.json.
//! No file, terminal input, model, journal or executor access.
use crate::{Result, fail};
use std::{ops::Range, sync::Arc};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;
mod fold;

/// Resource budgets refuse an oversized document/query as a whole, never a prefix.
#[derive(Clone, Copy, Debug)]
pub struct SearchLimits {
    pub source_bytes: usize,
    pub source_lines: usize,
    pub code_points: usize,
    pub query_bytes: usize,
}
impl Default for SearchLimits {
    fn default() -> Self {
        Self {
            source_bytes: 32 * 1024 * 1024,
            source_lines: 4 * 1024 * 1024,
            code_points: 4 * 1024 * 1024,
            query_bytes: crate::editor::MAX_INPUT,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchSegment {
    pub row: usize,
    pub start_col: usize,
    pub end_col: usize,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchMatch {
    pub segments: Vec<SearchSegment>,
}
impl SearchMatch {
    /// Stable first/last display-cell coordinates, matching the original helper.
    pub fn key(&self) -> String {
        match (self.segments.first(), self.segments.last()) {
            (Some(first), Some(last)) => format!(
                "{}:{}:{}:{}",
                first.row, first.start_col, last.row, last.end_col
            ),
            _ => String::new(),
        }
    }
}
/// Merged visible cells. Multiple scalar hits inside one grapheme produce one
/// range; the current match wins without enumerating every overlapping hit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchHighlight {
    pub row: usize,
    pub start_col: usize,
    pub end_col: usize,
    pub current: bool,
}
#[derive(Clone, Copy)]
struct Span {
    start: u32,
    end: u32,
    row: u32,
    column: u32,
    end_column: u32,
    linear: bool,
}
#[derive(Default)]
struct Corpus {
    points: Vec<char>,
    spans: Vec<Span>,
    rows: Vec<u32>,
}
/// Immutable compact matches. Segments are materialized only for requested rows
/// or a selected match; dense results retain eight bytes per match, not a Vec per hit.
#[derive(Clone, Default)]
pub struct SearchMatches {
    corpus: Arc<Corpus>,
    ranges: Arc<Vec<(u32, u32)>>,
}
impl SearchMatches {
    pub fn len(&self) -> usize {
        self.ranges.len()
    }
    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }
    /// First/last segments without materializing a potentially very long match.
    pub fn positions(&self, index: usize) -> Option<(SearchSegment, SearchSegment)> {
        let &(start, end) = self.ranges.get(index)?;
        let first = self.corpus.spans.partition_point(|s| s.end <= start);
        let last = self
            .corpus
            .spans
            .partition_point(|s| s.start < end)
            .checked_sub(1)?;
        let segment = |s: &Span| SearchSegment {
            row: s.row as usize,
            start_col: if s.linear {
                s.column + start.saturating_sub(s.start)
            } else {
                s.column
            } as usize,
            end_col: if s.linear {
                s.column + end.min(s.end) - s.start
            } else {
                s.end_column
            } as usize,
        };
        let mut first_segment = segment(self.corpus.spans.get(first)?);
        for span in &self.corpus.spans[first + 1..=last] {
            let next = segment(span);
            if next.row != first_segment.row || next.start_col > first_segment.end_col {
                break;
            }
            first_segment.end_col = first_segment.end_col.max(next.end_col);
        }
        let mut last_segment = segment(self.corpus.spans.get(last)?);
        for span in self.corpus.spans[first..last].iter().rev() {
            let previous = segment(span);
            if previous.row != last_segment.row || previous.end_col < last_segment.start_col {
                break;
            }
            last_segment.start_col = last_segment.start_col.min(previous.start_col);
        }
        Some((first_segment, last_segment))
    }
    /// Project complete results onto visible cells in source-span order. Work
    /// follows visible graphemes/runs, including dense zero-width scalar hits.
    pub fn highlights(&self, rows: Range<usize>, selected: Option<usize>) -> Vec<SearchHighlight> {
        let mut result: Vec<SearchHighlight> = Vec::new();
        if rows.is_empty() || self.is_empty() {
            return result;
        }
        let chosen = selected.and_then(|i| self.ranges.get(i)).copied();
        let from = self
            .corpus
            .spans
            .partition_point(|s| (s.row as usize) < rows.start);
        let mut push = |span: &Span, start, end, current| {
            let row = span.row as usize;
            if let Some(previous) = result.last_mut()
                && previous.row == row
                && previous.current == current
                && start <= previous.end_col
            {
                previous.end_col = previous.end_col.max(end);
            } else {
                result.push(SearchHighlight {
                    row,
                    start_col: start,
                    end_col: end,
                    current,
                });
            }
        };
        for span in &self.corpus.spans[from..] {
            if span.row as usize >= rows.end {
                break;
            }
            let hit = self.ranges.partition_point(|(_, end)| *end <= span.start);
            if !span.linear {
                if self
                    .ranges
                    .get(hit)
                    .is_some_and(|(start, _)| *start < span.end)
                {
                    push(
                        span,
                        span.column as usize,
                        span.end_column as usize,
                        chosen.is_some_and(|(a, b)| a < span.end && b > span.start),
                    );
                }
            } else {
                for (index, &(start, end)) in self.ranges.iter().enumerate().skip(hit) {
                    if start >= span.end {
                        break;
                    }
                    push(
                        span,
                        (span.column + start.saturating_sub(span.start)) as usize,
                        (span.column + end.min(span.end) - span.start) as usize,
                        selected == Some(index),
                    );
                }
            }
        }
        result
    }
    pub fn get(&self, index: usize) -> Option<SearchMatch> {
        let &(start, end) = self.ranges.get(index)?;
        let from = self.corpus.spans.partition_point(|span| span.end <= start);
        let mut segments: Vec<SearchSegment> = Vec::new();
        for span in &self.corpus.spans[from..] {
            if span.start >= end {
                break;
            }
            let first = if span.linear {
                span.column + start.saturating_sub(span.start)
            } else {
                span.column
            };
            let last = if span.linear {
                span.column + end.min(span.end) - span.start
            } else {
                span.end_column
            };
            if let Some(previous) = segments.last_mut()
                && previous.row == span.row as usize
                && first as usize <= previous.end_col
            {
                previous.end_col = previous.end_col.max(last as usize);
            } else {
                segments.push(SearchSegment {
                    row: span.row as usize,
                    start_col: first as usize,
                    end_col: last as usize,
                });
            }
        }
        Some(SearchMatch { segments })
    }
    /// Only hits intersecting a viewport, while `len` and navigation cover the
    /// complete accepted document. This does not build a visible-only index.
    pub fn in_rows(&self, rows: Range<usize>) -> impl Iterator<Item = (usize, SearchMatch)> + '_ {
        let first = self
            .corpus
            .rows
            .get(rows.start)
            .copied()
            .unwrap_or(u32::MAX);
        let end = self.corpus.rows.get(rows.end).copied().unwrap_or(u32::MAX);
        let from = self.ranges.partition_point(|(_, last)| *last <= first);
        let until = self.ranges.partition_point(|(start, _)| *start < end);
        (from..until.max(from)).filter_map(move |index| {
            let hit = self.get(index)?;
            hit.segments
                .iter()
                .any(|s| rows.contains(&s.row))
                .then_some((index, hit))
        })
    }
}
#[derive(Clone)]
pub struct SearchResult {
    pub matches: SearchMatches,
    pub changed: bool,
}
/// Caches exact rendered lines and normalized query spelling. Cooperative
/// cancellation/budget errors keep the preceding complete cache intact.
pub struct SearchIndex {
    limits: SearchLimits,
    lines: Option<Vec<String>>,
    query: String,
    matches: SearchMatches,
}
impl Default for SearchIndex {
    fn default() -> Self {
        Self::with_limits(SearchLimits::default())
    }
}
impl SearchIndex {
    pub fn with_limits(limits: SearchLimits) -> Self {
        Self {
            limits,
            lines: None,
            query: String::new(),
            matches: SearchMatches::default(),
        }
    }
    pub fn search(&mut self, lines: &[String], query: &str) -> Result<SearchResult> {
        self.search_cancellable(lines, query, || false)
    }
    pub fn search_cancellable(
        &mut self,
        lines: &[String],
        query: &str,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<SearchResult> {
        check(&mut cancelled)?;
        if lines.len() > self.limits.source_lines || query.len() > self.limits.query_bytes {
            return fail("Transcript search exceeds its document/query budget");
        }
        let mut bytes = 0_usize;
        let mut source_changed = self
            .lines
            .as_ref()
            .is_none_or(|old| old.len() != lines.len());
        for (row, line) in lines.iter().enumerate() {
            if row % 256 == 0 {
                check(&mut cancelled)?;
            }
            bytes = bytes
                .checked_add(line.len())
                .ok_or("Transcript search size overflow")?;
            if bytes > self.limits.source_bytes {
                return fail("Transcript search exceeds its document byte budget");
            }
            source_changed |= self.lines.as_ref().and_then(|old| old.get(row)) != Some(line);
        }
        let normalized = normalize(query, &mut cancelled)?;
        let changed = source_changed || normalized != self.query;
        if !changed {
            return Ok(SearchResult {
                matches: self.matches.clone(),
                changed: false,
            });
        }
        let corpus = if source_changed {
            Arc::new(Corpus::build(
                lines,
                self.limits.code_points,
                &mut cancelled,
            )?)
        } else {
            self.matches.corpus.clone()
        };
        let pattern: Vec<_> = normalized.chars().map(fold_char).collect();
        let ranges = Arc::new(find(&corpus.points, &pattern, &mut cancelled)?);
        check(&mut cancelled)?;
        let matches = SearchMatches { corpus, ranges };
        if source_changed {
            self.lines = Some(lines.to_vec());
        }
        self.query = normalized;
        self.matches = matches.clone();
        Ok(SearchResult { matches, changed })
    }
}
fn check(cancelled: &mut impl FnMut() -> bool) -> Result<()> {
    if cancelled() {
        fail("Transcript search cancelled")
    } else {
        Ok(())
    }
}
fn whitespace(ch: char) -> bool {
    matches!(ch, '\u{9}'..='\u{d}' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}
fn fold_char(ch: char) -> char {
    if ch.is_ascii() {
        return ch.to_ascii_lowercase();
    }
    fold::SIMPLE_FOLD
        .binary_search_by_key(&(ch as u32), |pair| pair.0)
        .ok()
        .and_then(|i| char::from_u32(fold::SIMPLE_FOLD[i].1))
        .unwrap_or(ch)
}
fn normalize(query: &str, cancelled: &mut impl FnMut() -> bool) -> Result<String> {
    let mut result = String::new();
    let mut separator = false;
    for (i, ch) in query.chars().enumerate() {
        if i % 4096 == 0 {
            check(cancelled)?;
        }
        if whitespace(ch) {
            separator |= !result.is_empty();
        } else {
            if separator {
                result.push(' ');
            }
            separator = false;
            result.push(ch);
        }
    }
    Ok(result)
}
impl Corpus {
    fn build(lines: &[String], limit: usize, cancelled: &mut impl FnMut() -> bool) -> Result<Self> {
        let mut corpus = Self::default();
        let mut separator = false;
        for (row, line) in lines.iter().enumerate() {
            check(cancelled)?;
            corpus.rows.push(u32::try_from(corpus.points.len())?);
            let plain = strip_sequences(line, cancelled)?;
            let mut column = 0_usize;
            for (i, grapheme) in plain.graphemes(true).enumerate() {
                if i % 1024 == 0 {
                    check(cancelled)?;
                }
                let width = if grapheme == "\t" {
                    3
                } else {
                    grapheme.width()
                };
                if grapheme.chars().all(whitespace) {
                    separator |= !corpus.points.is_empty();
                } else {
                    if separator {
                        corpus.points.push(' ');
                        separator = false;
                    }
                    let start = u32::try_from(corpus.points.len())?;
                    for ch in grapheme.chars() {
                        if corpus.points.len() % 4096 == 0 {
                            check(cancelled)?;
                        }
                        corpus.points.push(fold_char(ch));
                        if corpus.points.len() > limit {
                            return fail("Transcript search exceeds its code-point budget");
                        }
                    }
                    if corpus.points.len() > limit {
                        return fail("Transcript search exceeds its code-point budget");
                    }
                    let span = Span {
                        start,
                        end: u32::try_from(corpus.points.len())?,
                        row: u32::try_from(row)?,
                        column: u32::try_from(column)?,
                        end_column: u32::try_from(
                            column
                                .checked_add(width)
                                .ok_or("Transcript search column overflow")?,
                        )?,
                        linear: width == 1 && grapheme.len() == 1 && grapheme.is_ascii(),
                    };
                    if let Some(last) = corpus.spans.last_mut()
                        && last.linear
                        && span.linear
                        && last.row == span.row
                        && last.end == span.start
                        && last.end_column == span.column
                    {
                        last.end = span.end;
                        last.end_column = span.end_column;
                    } else {
                        corpus.spans.push(span);
                    }
                }
                column = column
                    .checked_add(width)
                    .ok_or("Transcript search column overflow")?;
            }
            separator |= !corpus.points.is_empty();
        }
        corpus.rows.push(u32::try_from(corpus.points.len())?);
        Ok(corpus)
    }
}
fn find(
    points: &[char],
    pattern: &[char],
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Vec<(u32, u32)>> {
    if pattern.is_empty() {
        return Ok(Vec::new());
    }
    let mut prefix = vec![0; pattern.len()];
    let mut at = 0;
    for i in 1..pattern.len() {
        if i % 4096 == 0 {
            check(cancelled)?;
        }
        while at > 0 && pattern[i] != pattern[at] {
            at = prefix[at - 1];
        }
        if pattern[i] == pattern[at] {
            at += 1;
        }
        prefix[i] = at;
    }
    at = 0;
    let mut ranges = Vec::new();
    for (i, ch) in points.iter().enumerate() {
        if i % 4096 == 0 {
            check(cancelled)?;
        }
        while at > 0 && *ch != pattern[at] {
            at = prefix[at - 1];
        }
        if *ch == pattern[at] {
            at += 1;
        }
        if at == pattern.len() {
            ranges.push((u32::try_from(i + 1 - at)?, u32::try_from(i + 1)?));
            at = 0;
        }
    }
    Ok(ranges)
}
/// Follow the original renderer's supported CSI/OSC/APC stripping. An unmatched
/// prefix stays literal. Failed suffix searches are memoized, keeping work linear.
fn strip_sequences(line: &str, cancelled: &mut impl FnMut() -> bool) -> Result<String> {
    let bytes = line.as_bytes();
    let mut result = String::new();
    let mut at = 0;
    let mut csi_dead = false;
    let mut string_dead = false;
    while let Some(relative) = line[at..].find('\x1b') {
        let start = at + relative;
        result.push_str(&line[at..start]);
        let mut end = None;
        match bytes.get(start + 1) {
            Some(b'[') if !csi_dead => {
                for (i, &byte) in bytes.iter().enumerate().skip(start + 2) {
                    if i % 4096 == 0 {
                        check(cancelled)?;
                    }
                    if matches!(byte, b'm' | b'G' | b'K' | b'H' | b'J') {
                        end = Some(i + 1);
                        break;
                    }
                }
                csi_dead = end.is_none();
            }
            Some(b']' | b'_') if !string_dead => {
                for i in start + 2..bytes.len() {
                    if i % 4096 == 0 {
                        check(cancelled)?;
                    }
                    if bytes[i] == 7 {
                        end = Some(i + 1);
                        break;
                    }
                    if bytes[i] == 27 && bytes.get(i + 1) == Some(&b'\\') {
                        end = Some(i + 2);
                        break;
                    }
                }
                string_dead = end.is_none();
            }
            _ => {}
        }
        if let Some(end) = end {
            at = end;
        } else {
            result.push('\x1b');
            at = start + 1;
        }
        check(cancelled)?;
    }
    result.push_str(&line[at..]);
    Ok(result)
}
#[cfg(test)]
mod tests;
