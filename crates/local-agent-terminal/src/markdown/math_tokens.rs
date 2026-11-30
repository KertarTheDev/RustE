//! Pi-compatible math delimiters, kept opaque to Markdown escape processing.
use super::{Kind, Node, parse_tree};
use pulldown_cmark::{Event, Tag};
use std::ops::Range;

pub(super) struct Formula {
    pub text: String,
    pub display: bool,
    raw: String,
}
pub(super) struct Prepared {
    pub source: String,
    pub formulas: Vec<Formula>,
    prefix: String,
}
impl Prepared {
    pub fn formula(&self, code: &str) -> Option<&Formula> {
        let index = code
            .strip_prefix(&self.prefix)?
            .strip_suffix('\u{f1001}')?
            .parse::<usize>()
            .ok()?;
        self.formulas.get(index)
    }

    /// Raw table fallback must retain the original delimiters, not the opaque
    /// code tokens used to keep Markdown escape processing out of formulas.
    pub fn restore_raw(&self, source: &str) -> Option<String> {
        if self.prefix.is_empty() {
            return Some(source.to_owned());
        }
        let marker = format!("`{}", self.prefix);
        let mut output = String::new();
        let mut rest = source;
        while let Some(at) = rest.find(&marker) {
            let code = &rest[at + 1..];
            let end = code.find('\u{f1001}')? + '\u{f1001}'.len_utf8();
            let formula = self.formula(&code[..end])?;
            if !code[end..].starts_with('`')
                || output
                    .len()
                    .checked_add(at)?
                    .checked_add(formula.raw.len())?
                    > super::MAX_WORK_BYTES
            {
                return None;
            }
            output.push_str(&rest[..at]);
            output.push_str(&formula.raw);
            rest = &code[end + 1..];
        }
        if output.len().checked_add(rest.len())? > super::MAX_WORK_BYTES {
            return None;
        }
        output.push_str(rest);
        Some(output)
    }
}

fn escaped(source: &str, at: usize) -> bool {
    source.as_bytes()[..at]
        .iter()
        .rev()
        .take_while(|b| **b == b'\\')
        .count()
        % 2
        == 1
}
fn pending_dollars(source: &str) -> bool {
    source
        .chars()
        .any(|c| "_^=+*/<>()[]|±≤≥≠≈∈→⇒∞∫∑√-".contains(c))
        || source
            .as_bytes()
            .windows(2)
            .any(|p| p[0] == b'\\' && p[1].is_ascii_alphabetic())
}
fn shell_name(source: &str) -> bool {
    let mut bytes = source.bytes();
    if !bytes
        .next()
        .is_some_and(|b| b.is_ascii_uppercase() || b == b'_')
    {
        return false;
    }
    let rest = &source.as_bytes()[1..];
    let word = rest
        .iter()
        .take_while(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || **b == b'_')
        .count();
    rest.len() == word
        || (rest.len() == word + 1
            && !rest[word].is_ascii_alphanumeric()
            && rest[word] != b'_'
            && !rest[word].is_ascii_whitespace())
}
fn identifier_start(source: &str) -> bool {
    source
        .as_bytes()
        .first()
        .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
}
fn continuation(prefix: &str) -> Option<String> {
    let mut rest = prefix.trim_start_matches(' ');
    while let Some(after) = rest.strip_prefix('>') {
        rest = after.trim_start_matches(' ');
    }
    if !rest.is_empty() {
        let marker = super::source_marker(rest)?;
        rest = rest.get(marker.len()..)?.trim_start_matches(' ');
    }
    rest.is_empty().then(|| {
        prefix
            .chars()
            .map(|c| if c == '>' { '>' } else { ' ' })
            .collect()
    })
}
fn collect(node: &Node<'_>, excluded: &mut Vec<Range<usize>>, contexts: &mut Vec<Range<usize>>) {
    match &node.kind {
        Kind::Element(Tag::CodeBlock(_) | Tag::HtmlBlock)
        | Kind::Leaf(Event::Code(_) | Event::Html(_) | Event::InlineHtml(_)) => {
            excluded.push(node.range.clone());
            return;
        }
        Kind::Element(Tag::Paragraph | Tag::Heading { .. } | Tag::TableCell | Tag::Item) => {
            contexts.push(node.range.clone())
        }
        Kind::Element(Tag::Link { .. } | Tag::Image { .. }) => {
            if let (Some(first), Some(last)) = (node.children.first(), node.children.last()) {
                excluded.push(node.range.start..first.range.start);
                excluded.push(last.range.end..node.range.end);
            } else {
                excluded.push(node.range.clone());
            }
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, excluded, contexts);
    }
}
fn content(source: &str, prefix: &str) -> String {
    source
        .split('\n')
        .enumerate()
        .map(|(i, line)| {
            if i == 0 {
                line
            } else {
                line.strip_prefix(prefix).unwrap_or(line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
struct Candidate {
    end: usize,
    body: Range<usize>,
    display: bool,
    pending: bool,
}

fn find_closing(
    source: &str,
    start: usize,
    end: usize,
    delimiter: &str,
    work: &mut usize,
) -> Option<usize> {
    let mut from = start;
    while from <= end {
        *work = work.checked_add(end - from)?;
        if *work > super::MAX_WORK_BYTES {
            return None;
        }
        let at = source[from..end].find(delimiter)? + from;
        if !escaped(source, at) {
            return Some(at);
        }
        from = at + delimiter.len();
    }
    None
}
fn candidate(
    source: &str,
    at: usize,
    scope_end: usize,
    block: bool,
    work: &mut usize,
) -> Option<Candidate> {
    let suffix = &source[at..];
    let (opening, closing) = if suffix.starts_with("$$") {
        ("$$", "$$")
    } else if suffix.starts_with("\\(") {
        ("\\(", "\\)")
    } else if suffix.starts_with("\\[") {
        ("\\[", "\\]")
    } else if suffix.starts_with('$') && !suffix[1..].starts_with(char::is_whitespace) {
        ("$", "$")
    } else {
        return None;
    };
    let begin = at + opening.len();
    if block && matches!(opening, "$$" | "\\[") {
        let mut from = begin;
        while let Some(close) = source[from..].find(closing).map(|i| i + from) {
            *work = work.checked_add(source.len() - from)?;
            if *work > super::MAX_WORK_BYTES {
                return None;
            }
            let after = close + closing.len();
            let tail = after
                + source[after..]
                    .bytes()
                    .take_while(|b| matches!(b, b' ' | b'\t'))
                    .count();
            if tail == source.len() || source[tail..].starts_with('\n') {
                if !source[begin..close].is_empty() {
                    return Some(Candidate {
                        end: tail + usize::from(tail < source.len()),
                        body: begin..close,
                        display: true,
                        pending: false,
                    });
                }
                break;
            }
            from = after;
        }
        if opening == "\\[" || pending_dollars(&source[begin..]) {
            return Some(Candidate {
                end: source.len(),
                body: begin..source.len(),
                display: true,
                pending: true,
            });
        }
    }
    let end = scope_end.min(source.len());
    let close = find_closing(source, begin, end, closing, work);
    if *work > super::MAX_WORK_BYTES {
        return None;
    }
    if let Some(close) = close {
        let text = &source[begin..close];
        let after = close + closing.len();
        if opening == "$"
            && (text.ends_with(char::is_whitespace)
                || source[after..].starts_with(|c: char| c.is_ascii_digit())
                || (shell_name(text) && identifier_start(&source[after..]))
                || text.contains('`'))
        {
            return None;
        }
        if text.is_empty() || text.contains('\n') {
            return None;
        }
        Some(Candidate {
            end: after,
            body: begin..close,
            display: false,
            pending: false,
        })
    } else if opening.starts_with('\\') || pending_dollars(&source[begin..end]) {
        Some(Candidate {
            end,
            body: begin..end,
            display: false,
            pending: true,
        })
    } else {
        None
    }
}

pub(super) fn prepare(source: &str) -> Option<Prepared> {
    let mut prepared = Prepared {
        source: source.to_owned(),
        formulas: Vec::new(),
        prefix: String::new(),
    };
    if !source.contains('$') && !source.contains("\\(") && !source.contains("\\[") {
        return Some(prepared);
    }
    let mut excluded = Vec::new();
    let mut contexts = Vec::new();
    let original = parse_tree(source, Some(&mut excluded))?;
    for node in &original {
        collect(node, &mut excluded, &mut contexts);
    }
    // An autolink's visible text is also its destination.
    fn autolinks(node: &Node<'_>, source: &str, excluded: &mut Vec<Range<usize>>) {
        if matches!(node.kind, Kind::Element(Tag::Link { .. }))
            && source
                .get(node.range.clone())
                .is_some_and(|s| s.starts_with('<'))
        {
            excluded.push(node.range.clone());
        }
        for child in &node.children {
            autolinks(child, source, excluded);
        }
    }
    for node in &original {
        autolinks(node, source, &mut excluded);
    }
    excluded.sort_by_key(|r| r.start);
    contexts.sort_by_key(|r| r.start);
    let mut merged: Vec<Range<usize>> = Vec::new();
    for range in excluded {
        if let Some(last) = merged.last_mut()
            && range.start <= last.end
        {
            last.end = last.end.max(range.end);
            continue;
        }
        merged.push(range);
    }
    for nonce in 0..16 {
        let prefix = format!("\u{f1000}math{nonce}:");
        if !source.contains(&prefix) {
            prepared.prefix = prefix;
            break;
        }
    }
    if prepared.prefix.is_empty() {
        return Some(prepared);
    }
    let mut output = String::new();
    let mut at = 0;
    let mut copied = 0;
    let mut work = source.len();
    while at < source.len() {
        let protected = merged.partition_point(|r| r.start <= at);
        if protected > 0 && merged[protected - 1].end > at {
            at = merged[protected - 1].end;
            continue;
        }
        if !matches!(source.as_bytes()[at], b'$' | b'\\') || escaped(source, at) {
            at += source[at..].chars().next()?.len_utf8();
            continue;
        }
        let context_at = contexts.partition_point(|r| r.start <= at);
        let context = contexts[..context_at].iter().rev().find(|r| r.end > at);
        let line = source[..at].rfind('\n').map_or(0, |n| n + 1);
        let prefix = &source[line..at];
        let next_prefix = continuation(prefix);
        let block = next_prefix.is_some();
        let scope_end = context.map_or(source.len(), |r| r.end);
        let scope_end = source[..scope_end].trim_end_matches('\n').len();
        let Some(token) = candidate(source, at, scope_end, block, &mut work) else {
            if work > super::MAX_WORK_BYTES {
                return None;
            }
            at += source[at..].chars().next()?.len_utf8();
            continue;
        };
        if token.end <= at || prepared.formulas.len() >= super::MAX_NODES {
            return None;
        }
        let raw = &source[at..token.end];
        let expression = content(
            &source[token.body.clone()],
            next_prefix.as_deref().unwrap_or(""),
        );
        let text = if token.pending {
            None
        } else {
            crate::math::render(
                if token.display {
                    expression.trim()
                } else {
                    &expression
                },
                token.display,
            )
        }
        .unwrap_or_else(|| {
            if token.display {
                raw.trim().to_owned()
            } else {
                raw.to_owned()
            }
        });
        output.push_str(&source[copied..at]);
        if token.display && context.is_some_and(|r| r.start < at && r.start < line) {
            output.push('\n');
            output.push_str(next_prefix.as_deref().unwrap_or(""));
        }
        output.push('`');
        output.push_str(&prepared.prefix);
        output.push_str(&prepared.formulas.len().to_string());
        output.push('\u{f1001}');
        output.push('`');
        if token.display {
            output.push('\n');
            output.push_str(next_prefix.as_deref().unwrap_or(""));
            output.push('\n');
        }
        prepared.formulas.push(Formula {
            text,
            display: token.display,
            raw: raw.to_owned(),
        });
        at = token.end;
        copied = at;
        if output.len() > super::MAX_WORK_BYTES {
            return None;
        }
    }
    output.push_str(&source[copied..]);
    prepared.source = output;
    Some(prepared)
}
