//! Display-only Markdown. Parsed strings are sanitized again after entity and
//! escape decoding; only renderer-produced SGR styles become terminal controls.
use crate::editor::safe;
use crate::transcript::Cancellation;
use crate::{Foreground, Theme};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;
mod math_tokens;
mod syntax;
mod table;

const MAX_NODES: usize = 100_000;
const MAX_DEPTH: usize = 64;
const MAX_WORK_BYTES: usize = 8 * 1024 * 1024;
const MAX_ROWS: usize = 16_384;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Style(u8, syntax::Class, Option<Foreground>);
impl Style {
    const BOLD: Self = Self(1, syntax::Class::Plain, None);
    const ITALIC: Self = Self(2, syntax::Class::Plain, None);
    const UNDERLINE: Self = Self(4, syntax::Class::Plain, None);
    const STRIKE: Self = Self(8, syntax::Class::Plain, None);
    const CODE: Self = Self(16, syntax::Class::Plain, None);
    const BLOCK_CODE: Self = Self(16 | 64, syntax::Class::Plain, None);
    const DIM: Self = Self(32, syntax::Class::Plain, None);
    fn with(self, other: Self) -> Self {
        Self(
            self.0 | other.0,
            if other.1 == syntax::Class::Plain {
                self.1
            } else {
                other.1
            },
            other.2.or(self.2),
        )
    }
    fn syntax(self, class: syntax::Class) -> Self {
        Self(self.0, class, self.2)
    }
    fn foreground(self, slot: Foreground) -> Self {
        Self(self.0, self.1, Some(slot))
    }
    fn effective(self, theme: &Theme) -> Self {
        if matches!(theme, Theme::Colors(_)) {
            self
        } else {
            Self(self.0, self.1, None)
        }
    }
    fn sgr(self, theme: &Theme, base: &str) -> String {
        let plain_code = match theme {
            Theme::Colors(colors) if self.0 & 64 == 0 => {
                colors.foreground_codes(Foreground::MdCode)
            }
            _ => syntax::Class::Plain.sgr(theme),
        };
        let mut codes: Vec<_> = [
            (1, "1"),
            (2, "3"),
            (4, "4"),
            (8, "9"),
            (16, plain_code),
            (32, "2"),
        ]
        .into_iter()
        .filter_map(|(bit, code)| {
            (self.0 & bit != 0 && (bit != 16 || self.1 == syntax::Class::Plain)).then_some(code)
        })
        .collect();
        if self.1 != syntax::Class::Plain {
            codes.push(self.1.sgr(theme));
        } else if self.0 & 16 == 0
            && let (Theme::Colors(colors), Some(slot)) = (theme, self.2)
        {
            codes.push(colors.foreground_codes(slot));
        }
        if theme != &Theme::Terminal {
            return if codes.is_empty() {
                base.into()
            } else {
                format!("{base}\x1b[{}m", codes.join(";"))
            };
        }
        format!(
            "\x1b[0{}m",
            codes.iter().map(|s| format!(";{s}")).collect::<String>()
        )
    }
}

#[derive(Clone)]
struct Span {
    text: String,
    style: Style,
}
#[derive(Clone, Default)]
pub(crate) struct Line(Vec<Span>);
impl Line {
    fn split_off(&mut self, cut: usize) -> Self {
        let mut suffix = Self::default();
        let mut offset = 0;
        for mut span in std::mem::take(&mut self.0) {
            let end = offset + span.text.len();
            if end <= cut {
                self.0.push(span);
            } else if offset >= cut {
                suffix.0.push(span);
            } else {
                let text = span.text.split_off(cut - offset);
                let style = span.style;
                self.0.push(span);
                suffix.0.push(Span { text, style });
            }
            offset = end;
        }
        suffix
    }
    fn trim_start(&mut self) {
        while let Some(first) = self.0.first_mut() {
            let bytes: usize = first
                .text
                .graphemes(true)
                .take_while(|g| g.chars().all(char::is_whitespace))
                .map(str::len)
                .sum();
            first.text.drain(..bytes);
            if !first.text.is_empty() {
                break;
            }
            self.0.remove(0);
        }
    }
    fn push(&mut self, text: &str, style: Style) {
        if text.is_empty() {
            return;
        }
        if let Some(last) = self.0.last_mut().filter(|s| s.style == style) {
            last.text.push_str(text);
        } else {
            self.0.push(Span {
                text: text.into(),
                style,
            });
        }
    }
    fn extend(&mut self, other: Self) {
        for span in other.0 {
            self.push(&span.text, span.style);
        }
    }
    pub(crate) fn plain(&self) -> String {
        self.0.iter().map(|s| s.text.as_str()).collect()
    }
    pub(crate) fn emit(&self, color: bool, theme: &Theme) -> String {
        self.emit_with_base(color, theme, theme.base_sgr())
    }
    pub(crate) fn emit_with_base(&self, color: bool, theme: &Theme, base: &str) -> String {
        if !color {
            return self.plain();
        }
        let mut output = String::new();
        let mut current = Style::default();
        for span in &self.0 {
            let style = span.style.effective(theme);
            if style != current {
                output.push_str(&style.sgr(theme, base));
                current = style;
            }
            output.push_str(&span.text);
        }
        if current != Style::default() {
            output.push_str(base);
        }
        output
    }
}

struct Budget(usize);
impl Budget {
    fn text(&mut self, value: &str, style: Style) -> Option<Line> {
        let text = safe(value);
        self.0 = self.0.checked_add(text.len())?;
        if self.0 > MAX_WORK_BYTES {
            return None;
        }
        let mut line = Line::default();
        line.push(&text, style);
        Some(line)
    }
}

enum Kind<'a> {
    Element(Tag<'a>),
    Leaf(Event<'a>),
}
struct Node<'a> {
    kind: Kind<'a>,
    range: Range<usize>,
    children: Vec<Node<'a>>,
}
fn tree(source: &str) -> Option<Vec<Node<'_>>> {
    parse_tree(source, None)
}
fn parse_tree<'a>(
    source: &'a str,
    definitions: Option<&mut Vec<Range<usize>>>,
) -> Option<Vec<Node<'a>>> {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH;
    let mut roots = Vec::new();
    let mut stack: Vec<Node<'_>> = Vec::new();
    let mut text_bytes = 0_usize;
    let parser = Parser::new_ext(source, options);
    if let Some(definitions) = definitions {
        definitions.extend(
            parser
                .reference_definitions()
                .iter()
                .map(|(_, def)| def.span.clone()),
        );
    }
    for (count, (event, range)) in parser.into_offset_iter().enumerate() {
        source.get(range.clone())?;
        if count >= MAX_NODES || stack.len() >= MAX_DEPTH {
            return None;
        }
        let size = match &event {
            Event::Start(
                Tag::Link {
                    dest_url,
                    title,
                    id,
                    ..
                }
                | Tag::Image {
                    dest_url,
                    title,
                    id,
                    ..
                },
            ) => dest_url.len() + title.len() + id.len(),
            Event::Text(s)
            | Event::Code(s)
            | Event::Html(s)
            | Event::InlineHtml(s)
            | Event::InlineMath(s)
            | Event::DisplayMath(s)
            | Event::FootnoteReference(s) => s.len(),
            _ => 0,
        };
        text_bytes = text_bytes.checked_add(size)?;
        if text_bytes > MAX_WORK_BYTES {
            return None;
        }
        let node = match event {
            Event::Start(tag) => {
                stack.push(Node {
                    kind: Kind::Element(tag),
                    range,
                    children: Vec::new(),
                });
                continue;
            }
            Event::End(end) => {
                let node = stack.pop()?;
                if !matches!(&node.kind, Kind::Element(tag) if tag.to_end() == end) {
                    return None;
                }
                node
            }
            event => Node {
                kind: Kind::Leaf(event),
                range,
                children: Vec::new(),
            },
        };
        if let Some(parent) = stack.last_mut() {
            parent.children.push(node);
        } else {
            roots.push(node);
        }
    }
    stack.is_empty().then_some(roots)
}

/// Wrap the assembled text before assigning styles, so a grapheme spanning
/// adjacent parser/style nodes remains one terminal cell sequence.
fn wrap(line: &Line, width: usize) -> Option<Vec<Line>> {
    let width = width.max(1);
    let plain = line.plain();
    let mut rows = vec![Line::default()];
    let mut column = 0;
    let mut spans = line.0.iter();
    let mut span = spans.next();
    let mut span_end = span.map_or(0, |s| s.text.len());
    let mut last_break = None;
    let mut bytes = 0;
    let mut had_word = false;
    let mut previous_space = false;
    let mut trim_leading = false;
    for (offset, grapheme) in plain.grapheme_indices(true) {
        while offset >= span_end {
            span = spans.next();
            span_end += span.map_or(0, |s| s.text.len());
            if span.is_none() {
                break;
            }
        }
        let mut style = span.map_or(Style::default(), |s| s.style);
        while offset + grapheme.len() > span_end {
            span = spans.next();
            let Some(next) = span else { break };
            span_end += next.text.len();
            style = style.with(next.style);
        }
        if grapheme == "\n" {
            rows.push(Line::default());
            if rows.len() > MAX_ROWS {
                return None;
            }
            column = 0;
            last_break = None;
            bytes = 0;
            had_word = false;
            previous_space = false;
            trim_leading = false;
            continue;
        }
        let whitespace = grapheme.chars().all(char::is_whitespace);
        if trim_leading && whitespace {
            continue;
        }
        trim_leading = false;
        let cells = grapheme.width();
        if column + cells > width && bytes > 0 {
            if let Some(cut) = last_break {
                let mut tail = rows.last_mut().unwrap().split_off(cut);
                tail.trim_start();
                let tail_text = tail.plain();
                bytes = tail_text.len();
                column = tail_text.width();
                had_word = !tail_text.is_empty();
                rows.push(tail);
            } else {
                rows.push(Line::default());
                column = 0;
                bytes = 0;
                had_word = false;
            }
            if rows.len() > MAX_ROWS {
                return None;
            }
            last_break = None;
            previous_space = false;
            trim_leading = bytes == 0;
            if whitespace && trim_leading {
                continue;
            }
            trim_leading = false;
        }
        if column + cells > width && bytes > 0 {
            rows.push(Line::default());
            if rows.len() > MAX_ROWS {
                return None;
            }
            column = 0;
            bytes = 0;
            had_word = false;
            previous_space = false;
            last_break = None;
            if whitespace {
                trim_leading = true;
                continue;
            }
        }
        if whitespace && had_word && !previous_space {
            last_break = Some(bytes);
        }
        if cells <= width {
            rows.last_mut().unwrap().push(grapheme, style);
            column += cells;
            bytes += grapheme.len();
        } else {
            rows.last_mut().unwrap().push("?", style);
            column += 1;
            bytes += 1;
        }
        had_word |= !whitespace;
        previous_space = whitespace;
    }
    if rows.len() > 1 && rows.last().is_some_and(|r| r.0.is_empty()) && !plain.ends_with('\n') {
        rows.pop();
    }
    Some(rows)
}

struct Renderer<'a> {
    source: &'a str,
    math: &'a math_tokens::Prepared,
    human: bool,
    color: bool,
    cancellation: Option<&'a Cancellation>,
    budget: Budget,
}
impl Renderer<'_> {
    fn raw(&mut self, node: &Node<'_>, style: Style) -> Option<Line> {
        self.budget
            .text(self.source.get(node.range.clone())?, style)
    }
    fn inline(&mut self, nodes: &[Node<'_>], style: Style) -> Option<Line> {
        let mut output = Line::default();
        let mut previous_end = None;
        for node in nodes {
            if self.cancellation.is_some_and(Cancellation::cancelled) {
                return None;
            }
            let line = match &node.kind {
                Kind::Leaf(Event::Text(text)) => {
                    let raw = self.source.get(node.range.clone())?;
                    // Pi keeps escaped punctuation visible in human requests.
                    let preserve = self.human
                        && raw == text.as_ref()
                        && node.range.start > 0
                        && previous_end.is_none_or(|end| end < node.range.start)
                        && self.source.as_bytes()[node.range.start - 1] == b'\\'
                        && raw.chars().next().is_some_and(|c| c.is_ascii_punctuation());
                    let mut line = if preserve {
                        self.budget.text("\\", style)?
                    } else {
                        Line::default()
                    };
                    line.extend(self.budget.text(text, style)?);
                    line
                }
                Kind::Leaf(Event::Code(text)) => {
                    if let Some(formula) = self.math.formula(text) {
                        self.budget.text(&formula.text, style)?
                    } else {
                        self.budget.text(text, style.with(Style::CODE))?
                    }
                }
                Kind::Leaf(Event::Html(text) | Event::InlineHtml(text)) => {
                    self.budget.text(text, style)?
                }
                Kind::Leaf(Event::SoftBreak | Event::HardBreak) => self.budget.text("\n", style)?,
                Kind::Leaf(Event::TaskListMarker(checked)) => self
                    .budget
                    .text(if *checked { "[x] " } else { "[ ] " }, style)?,
                Kind::Element(Tag::Emphasis) => {
                    self.inline(&node.children, style.with(Style::ITALIC))?
                }
                Kind::Element(Tag::Strong) => {
                    self.inline(&node.children, style.with(Style::BOLD))?
                }
                Kind::Element(Tag::Strikethrough) => {
                    let raw = self.source.get(node.range.clone())?;
                    let adjacent = self.source[..node.range.start].ends_with('~')
                        || self.source[node.range.end..].starts_with('~');
                    if raw.starts_with("~~") && raw.ends_with("~~") && !adjacent {
                        self.inline(&node.children, style.with(Style::STRIKE))?
                    } else {
                        let first = node.children.first()?;
                        let last = node.children.last()?;
                        let mut line = self
                            .budget
                            .text(self.source.get(node.range.start..first.range.start)?, style)?;
                        line.extend(self.inline(&node.children, style)?);
                        line.extend(
                            self.budget
                                .text(self.source.get(last.range.end..node.range.end)?, style)?,
                        );
                        line
                    }
                }
                Kind::Element(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => {
                    let image = matches!(&node.kind, Kind::Element(Tag::Image { .. }));
                    let mut line = self.inline(
                        &node.children,
                        style.with(Style::UNDERLINE).foreground(Foreground::MdLink),
                    )?;
                    let label = line.plain();
                    if image {
                        let mut prefix = self.budget.text("[image: ", style)?;
                        prefix.extend(line);
                        prefix.extend(self.budget.text("]", style)?);
                        line = prefix;
                    }
                    if image
                        || (label != dest_url.as_ref()
                            && Some(label.as_str()) != dest_url.strip_prefix("mailto:"))
                    {
                        line.extend(self.budget.text(
                            &format!(" ({dest_url})"),
                            style.foreground(Foreground::MdLinkUrl),
                        )?);
                    }
                    line
                }
                Kind::Element(_) => self.inline(&node.children, style)?,
                _ => self.raw(node, style)?,
            };
            output.extend(line);
            previous_end = Some(node.range.end);
        }
        Some(output)
    }

    fn blocks(&mut self, nodes: &[Node<'_>], width: usize, style: Style) -> Option<Vec<Line>> {
        let mut rows = Vec::new();
        let mut at = 0;
        let mut previous_end = None;
        while at < nodes.len() {
            if self.cancellation.is_some_and(Cancellation::cancelled) {
                return None;
            }
            let node = &nodes[at];
            let mut block = match &node.kind {
                Kind::Element(Tag::Paragraph) => wrap(&self.inline(&node.children, style)?, width)?,
                Kind::Element(Tag::Heading { level, .. }) => {
                    let heading = style
                        .foreground(Foreground::MdHeading)
                        .with(Style::BOLD)
                        .with(if *level == HeadingLevel::H1 {
                            Style::UNDERLINE
                        } else {
                            Style::default()
                        });
                    let mut text = if *level as usize >= 3 {
                        self.budget
                            .text(&format!("{} ", "#".repeat(*level as usize)), heading)?
                    } else {
                        Line::default()
                    };
                    text.extend(self.inline(&node.children, heading)?);
                    wrap(&text, width)?
                }
                Kind::Element(Tag::CodeBlock(kind)) => {
                    let info = match kind {
                        CodeBlockKind::Fenced(info) => info.as_ref(),
                        CodeBlockKind::Indented => "",
                    };
                    let mut code = self.inline(&node.children, style.with(Style::BLOCK_CODE))?;
                    if matches!(kind, CodeBlockKind::Fenced(_)) {
                        let raw = self.source.get(node.range.clone())?.trim_start_matches(' ');
                        let marker = raw.as_bytes().first().copied().unwrap_or(0);
                        let count = raw.bytes().take_while(|b| *b == marker).count();
                        if matches!(marker, b'`' | b'~')
                            && count >= 3
                            && let Some(last) = code.0.last_mut()
                        {
                            let partial = last.text.rsplit('\n').next().unwrap_or("");
                            if !partial.is_empty()
                                && partial.len() < count
                                && partial.bytes().all(|b| b == marker)
                            {
                                last.text.truncate(last.text.len() - partial.len());
                            }
                        }
                    }
                    if let Some(last) = code.0.last_mut()
                        && last.text.ends_with('\n')
                    {
                        last.text.pop();
                    }
                    if self.color {
                        let source = code.plain();
                        if let Some(tokens) =
                            syntax::highlight_cancellable(&source, info, self.cancellation)
                        {
                            let mut highlighted = Line::default();
                            for token in tokens {
                                highlighted.extend(self.budget.text(
                                    source.get(token.range)?,
                                    style.with(Style::BLOCK_CODE).syntax(token.class),
                                )?);
                            }
                            code = highlighted;
                        }
                    }
                    let mut lines = wrap(
                        &self.budget.text(
                            &format!("```{info}"),
                            style
                                .with(Style::DIM)
                                .foreground(Foreground::MdCodeBlockBorder),
                        )?,
                        width,
                    )?;
                    let indent = if width > 2 { "  " } else { "" };
                    for line in wrap(&code, width.saturating_sub(indent.len()).max(1))? {
                        let mut prefixed = self.budget.text(indent, style)?;
                        prefixed.extend(line);
                        lines.push(prefixed);
                    }
                    lines.extend(wrap(
                        &self.budget.text(
                            "```",
                            style
                                .with(Style::DIM)
                                .foreground(Foreground::MdCodeBlockBorder),
                        )?,
                        width,
                    )?);
                    lines
                }
                Kind::Element(Tag::BlockQuote(_)) => {
                    let prefix = if width > 2 { "│ " } else { "" };
                    let lines = self.blocks(
                        &node.children,
                        width.saturating_sub(prefix.width()).max(1),
                        style.with(Style::ITALIC).foreground(Foreground::MdQuote),
                    )?;
                    let mut result = Vec::new();
                    for line in lines {
                        let mut prefixed = self.budget.text(
                            prefix,
                            style.with(Style::DIM).foreground(Foreground::MdQuoteBorder),
                        )?;
                        prefixed.extend(line);
                        result.push(prefixed);
                    }
                    result
                }
                Kind::Element(Tag::List(start)) => self.list(node, *start, width, style)?,
                Kind::Element(Tag::Table(align)) => self.table(node, align, width, style)?,
                Kind::Leaf(Event::Rule) => vec![self.budget.text(
                    &"─".repeat(width.min(80)),
                    style.with(Style::DIM).foreground(Foreground::MdHr),
                )?],
                Kind::Element(Tag::HtmlBlock) => wrap(&self.inline(&node.children, style)?, width)?,
                _ => {
                    let from = at;
                    while at + 1 < nodes.len() && is_inline(&nodes[at + 1]) {
                        at += 1;
                    }
                    wrap(&self.inline(&nodes[from..=at], style)?, width)?
                }
            };
            let source_gap = previous_end.is_some_and(|end| {
                self.source
                    .get(end..node.range.start)
                    .is_some_and(|s| s.contains('\n'))
            });
            if !rows.is_empty() && (needs_gap(node) || source_gap) {
                rows.push(Line::default());
            }
            rows.append(&mut block);
            if rows.len() > MAX_ROWS {
                return None;
            }
            at += 1;
            previous_end = Some(nodes[at - 1].range.end);
        }
        Some(rows)
    }

    fn list(
        &mut self,
        node: &Node<'_>,
        start: Option<u64>,
        width: usize,
        style: Style,
    ) -> Option<Vec<Line>> {
        let mut rows = Vec::new();
        for (index, item) in node.children.iter().enumerate() {
            let original = self.source.get(item.range.clone())?;
            let marker = if self.human {
                source_marker(original)
            } else {
                None
            }
            .unwrap_or_else(|| {
                start.map_or_else(
                    || "- ".into(),
                    |n| format!("{}. ", n.saturating_add(index as u64)),
                )
            });
            let marker = if marker.width() < width {
                marker
            } else {
                String::new()
            };
            let mut first = true;
            let mut at = 0;
            while at < item.children.len() {
                let child = &item.children[at];
                if let Kind::Element(Tag::List(n)) = &child.kind {
                    if first && !marker.is_empty() {
                        rows.extend(wrap(
                            &self.budget.text(
                                marker.trim_end(),
                                style.foreground(Foreground::MdListBullet),
                            )?,
                            width,
                        )?);
                        first = false;
                    }
                    let indent = if width > 4 { "    " } else { "" };
                    for line in
                        self.list(child, *n, width.saturating_sub(indent.len()).max(1), style)?
                    {
                        let mut prefixed = self.budget.text(indent, style)?;
                        prefixed.extend(line);
                        rows.push(prefixed);
                    }
                } else {
                    let from = at;
                    if is_inline(child) {
                        while at + 1 < item.children.len() && is_inline(&item.children[at + 1]) {
                            at += 1;
                        }
                    }
                    let lines = self.blocks(
                        &item.children[from..=at],
                        width.saturating_sub(marker.width()).max(1),
                        style,
                    )?;
                    for line in lines {
                        let prefix = if first {
                            marker.clone()
                        } else {
                            " ".repeat(marker.width())
                        };
                        let mut prefixed = self
                            .budget
                            .text(&prefix, style.foreground(Foreground::MdListBullet))?;
                        prefixed.extend(line);
                        rows.push(prefixed);
                        first = false;
                    }
                }
                at += 1;
            }
            if first {
                rows.extend(wrap(
                    &self.budget.text(
                        marker.trim_end(),
                        style.foreground(Foreground::MdListBullet),
                    )?,
                    width,
                )?);
            }
            if rows.len() > MAX_ROWS {
                return None;
            }
        }
        Some(rows)
    }
}

fn source_marker(source: &str) -> Option<String> {
    let source = source.trim_start_matches(' ');
    let bytes = source.as_bytes();
    let end = if bytes.first().is_some_and(|b| b"-+*".contains(b)) {
        1
    } else {
        let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
        if !(1..=9).contains(&digits) || !bytes.get(digits).is_some_and(|b| b".)".contains(b)) {
            return None;
        }
        digits + 1
    };
    bytes
        .get(end)
        .is_some_and(u8::is_ascii_whitespace)
        .then(|| format!("{} ", &source[..end]))
}
fn is_inline(node: &Node<'_>) -> bool {
    matches!(&node.kind, Kind::Leaf(event) if !matches!(event, Event::Rule))
        || matches!(
            &node.kind,
            Kind::Element(
                Tag::Emphasis
                    | Tag::Strong
                    | Tag::Strikethrough
                    | Tag::Link { .. }
                    | Tag::Image { .. }
            )
        )
}
fn needs_gap(node: &Node<'_>) -> bool {
    matches!(
        &node.kind,
        Kind::Element(
            Tag::Paragraph
                | Tag::Heading { .. }
                | Tag::CodeBlock(_)
                | Tag::BlockQuote(_)
                | Tag::Table(_)
        )
    )
}

pub(crate) struct Formatted {
    pub(crate) rows: Vec<Line>,
    pub(crate) inline_first: bool,
}
pub(crate) fn format(source: &str, width: usize, human: bool, color: bool) -> Option<Formatted> {
    format_with_cancel(source, width, human, color, None)
}

pub(crate) fn format_with_cancel(
    source: &str,
    width: usize,
    human: bool,
    color: bool,
    cancellation: Option<&Cancellation>,
) -> Option<Formatted> {
    if cancellation.is_some_and(Cancellation::cancelled) {
        return None;
    }
    let math = math_tokens::prepare(source)?;
    let nodes = tree(&math.source)?;
    let inline_first = nodes
        .first()
        .is_none_or(|n| matches!(&n.kind, Kind::Element(Tag::Paragraph)) && !(n.children.len() == 1 && matches!(&n.children[0].kind, Kind::Leaf(Event::Code(code)) if math.formula(code).is_some_and(|f|f.display))));
    let mut renderer = Renderer {
        source: &math.source,
        math: &math,
        human,
        color,
        cancellation,
        budget: Budget(0),
    };
    let rows = renderer.blocks(&nodes, width.max(1), Style::default())?;
    Some(Formatted { rows, inline_first })
}

#[cfg(test)]
mod tests {
    use super::*;
    include!("../tests/fixtures/pi_math_markdown_cases.rs");
    include!("../tests/fixtures/pi_table_markdown_cases.rs");

    #[test]
    fn inline_code_renders_each_line_ending_as_one_space() {
        for (source, single_line) in [
            ("before `alpha\nbeta` after", "before `alpha beta` after"),
            ("> `alpha\n> beta`", "> `alpha beta`"),
            ("- `alpha\n  beta`", "- `alpha beta`"),
            ("before ` \n ` after", "before `   ` after"),
        ] {
            let expected = plain(single_line, 160, false);
            for ending in ["\n", "\r\n", "\r"] {
                let input = source.replace('\n', ending);
                assert_eq!(plain(&input, 160, false), expected, "{input:?}");
            }
        }
    }

    #[test]
    fn syntax_colors_preserve_wrapped_code_graphemes_and_plain_rows() {
        let source =
            "```rust\nlet name = \"e\u{301} 界 👩\u{200d}💻\"; // kept\n/* first\nsecond */\n```";
        for width in 1..=80 {
            let colored = format(source, width, false, true).unwrap();
            let plain = format(source, width, false, false).unwrap();
            assert_eq!(colored.rows.len(), plain.rows.len());
            for (colored, plain) in colored.rows.iter().zip(&plain.rows) {
                let text = colored.emit(true, &Theme::Terminal);
                assert_eq!(without_sgr(&text), plain.emit(false, &Theme::Terminal));
                assert!(plain.emit(false, &Theme::Terminal).width() <= width);
                for grapheme in ["e\u{301}", "👩\u{200d}💻"] {
                    if plain.emit(false, &Theme::Terminal).contains(grapheme) {
                        assert!(text.contains(grapheme));
                    }
                }
                if text.contains('\x1b') {
                    assert!(text.ends_with("\x1b[0m"));
                }
            }
        }
        let joined = format(source, 120, false, true)
            .unwrap()
            .rows
            .iter()
            .map(|r| r.emit(true, &Theme::Terminal))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(joined.contains("\x1b[0;35mlet") && joined.contains("\x1b[0;90m// kept"));
        assert_eq!(
            plain("```unknown\nlet n = 42;\n```", 120, false)[1],
            "  let n = 42;"
        );
    }

    #[test]
    fn syntax_controls_stay_data_and_plain_view_never_adds_sgr() {
        let source = "```python\nvalue = '\x1b]52;data\x07\u{202e}' # comment\n```";
        let colored = format(source, 120, false, true).unwrap();
        let plain = format(source, 120, false, false).unwrap();
        assert_eq!(
            colored
                .rows
                .iter()
                .map(|r| without_sgr(&r.emit(true, &Theme::Terminal)))
                .collect::<Vec<_>>(),
            plain
                .rows
                .iter()
                .map(|r| r.emit(false, &Theme::Terminal))
                .collect::<Vec<_>>()
        );
        assert!(
            colored
                .rows
                .iter()
                .all(|r| !r.emit(true, &Theme::Terminal).contains("\x1b]52;")
                    && !r.emit(true, &Theme::Terminal).contains('\u{202e}'))
        );
        let mut view = crate::transcript::Transcript::default();
        view.push(crate::transcript::Role::Assistant, source);
        assert!(!view.render_markdown(120, false).join("\n").contains('\x1b'));
        assert!(view.render(120).join("\n").contains("```python"));
    }

    #[test]
    fn table_markdown_matches_the_pinned_pi_component() {
        let mut mismatches = Vec::new();
        for case in TABLE_MARKDOWN_CASES {
            let actual: Vec<_> = plain(case.source, case.width, case.human)
                .into_iter()
                .map(|row| row.trim_end().to_owned())
                .filter(|row| !row.is_empty())
                .collect();
            if actual != case.expected {
                mismatches.push((case.id, actual, case.expected));
            }
        }
        assert!(
            mismatches.is_empty(),
            "Table layout mismatches: {mismatches:?}"
        );
    }

    #[test]
    fn narrow_table_fallback_restores_original_math_spelling() {
        let source = "| $x^2$ |\n|---|\n| \\(\\alpha\\) |";
        let rows = plain(source, 3, false);
        let joined: String = rows
            .join("")
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        assert_eq!(
            joined,
            source
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect::<String>()
        );
        assert!(!joined.contains('\u{f1000}') && !joined.contains('\u{f1001}'));
    }

    #[test]
    fn mathematical_markdown_matches_the_pinned_pi_component() {
        let mut mismatches = Vec::new();
        for case in MATH_MARKDOWN_CASES {
            let actual = plain(case.source, case.width, case.human);
            if actual != case.expected {
                mismatches.push((case.id, actual, case.expected));
            }
        }
        assert!(
            mismatches.is_empty(),
            "Math Markdown mismatches: {mismatches:?}"
        );
    }

    #[test]
    fn mathematical_labels_render_without_changing_destinations_or_literals() {
        let source = "|Value|\n|---|\n|$x^2$|\n\n[Value $x^2$](https://example.test/$HOME)\n\n[Reference $x^2$][id]\n\n[id]: https://example.test/$USER\n";
        let rows = plain(source, 120, false).join("\n");
        assert!(rows.contains("x²"));
        assert!(rows.contains("Value x² (https://example.test/$HOME)"));
        assert!(rows.contains("Reference x² (https://example.test/$USER)"));
        assert_eq!(plain("`$x^2$`", 100, false), ["$x^2$"]);
    }

    fn plain(source: &str, width: usize, human: bool) -> Vec<String> {
        format(source, width, human, false)
            .unwrap()
            .rows
            .iter()
            .map(|r| r.emit(false, &Theme::Terminal))
            .collect()
    }

    #[test]
    fn leading_wide_grapheme_fallback_does_not_add_an_empty_row() {
        for human in [false, true] {
            for (source, expected) in [
                ("界", vec!["?"]),
                ("👩\u{200d}💻", vec!["?"]),
                ("**界**", vec!["?"]),
                ("a\n界", vec!["a", "?"]),
                ("# 界", vec!["?"]),
                ("> 界", vec!["?"]),
                ("- 界", vec!["?"]),
                ("界abc", vec!["?", "a", "b", "c"]),
            ] {
                for width in [0, 1] {
                    assert_eq!(
                        plain(source, width, human),
                        expected,
                        "{source:?}, human={human}, width={width}"
                    );
                    let colored = format(source, width, human, true).unwrap();
                    assert_eq!(
                        colored
                            .rows
                            .iter()
                            .map(|row| without_sgr(&row.emit(true, &Theme::Terminal)))
                            .collect::<Vec<_>>(),
                        expected
                    );
                }
            }
        }
    }

    #[test]
    fn public_transcript_keeps_first_wide_grapheme_with_its_role() {
        use crate::transcript::{Role, Transcript};
        for source in ["界", "👩\u{200d}💻"] {
            let mut view = Transcript::default();
            view.push(Role::Assistant, source);
            let literal = view.render(12);
            assert_eq!(literal, ["Assistant: ".to_owned(), format!("  │ {source}")]);
            assert_eq!(view.render_markdown(12, false), ["Assistant: ?"]);
            assert_eq!(view.render_markdown_live(12, false), ["Assistant: ?"]);
            assert_eq!(
                view.render_markdown(12, true)
                    .iter()
                    .map(|row| without_sgr(row))
                    .collect::<Vec<_>>(),
                ["Assistant: ?"]
            );
            assert_eq!(view.render(12), literal);
        }
    }
    fn without_sgr(text: &str) -> String {
        let mut output = String::new();
        let mut input = text.chars();
        while let Some(c) = input.next() {
            if c != '\x1b' {
                output.push(c);
                continue;
            }
            assert_eq!(input.next(), Some('['));
            let mut code = String::new();
            for c in input.by_ref() {
                if c == 'm' {
                    break;
                }
                assert!(c.is_ascii_digit() || c == ';');
                code.push(c);
            }
            assert!(code.split(';').all(|c| {
                [
                    "0", "1", "2", "3", "4", "9", "31", "32", "33", "34", "35", "36", "37", "90",
                ]
                .contains(&c)
            }));
        }
        output
    }

    #[test]
    fn common_blocks_and_inline_markup_preserve_their_visible_content() {
        let source = "# Heading\n\n**bold** *italic* `code` ~~gone~~ ~literal~\nsoft  \nhard\n\n### Small\n\n---\n\n<div>literal HTML</div>\n\n$math$";
        let rows = plain(source, 80, false);
        assert!(rows.contains(&"Heading".into()));
        assert!(rows.contains(&"bold italic code gone ~literal~".into()));
        assert!(rows.contains(&"soft".into()) && rows.contains(&"hard".into()));
        assert!(rows.contains(&"### Small".into()));
        assert!(rows.contains(&"─".repeat(80)));
        assert!(rows.contains(&"<div>literal HTML</div>".into()));
        assert!(rows.contains(&"math".into()));
    }

    #[test]
    fn nested_styles_reset_each_row_and_never_split_a_grapheme() {
        let source = "**bold *both*** and `code` ~~gone~~ e**\u{301}** 👩**\u{200d}💻**";
        for width in 1..=40 {
            let doc = format(source, width, false, true).unwrap();
            for row in doc.rows {
                let colored = row.emit(true, &Theme::Terminal);
                assert_eq!(without_sgr(&colored), row.emit(false, &Theme::Terminal));
                assert!(row.emit(false, &Theme::Terminal).width() <= width);
                assert!(!colored.contains("👩\x1b"));
                if row.emit(false, &Theme::Terminal).contains("e\u{301}") {
                    assert!(colored.contains("e\u{301}"));
                }
                if colored.contains('\x1b') {
                    assert_eq!(
                        colored.rsplit("\x1b[").next().unwrap().split('m').next(),
                        Some("0")
                    );
                }
            }
        }
        let text = plain(source, 80, false).join("\n");
        assert_eq!(text, "bold both and code gone e\u{301} 👩\u{200d}💻");
    }

    #[test]
    fn decoded_entities_html_and_link_destinations_cannot_emit_terminal_controls() {
        let source = "**&#27;[2J** &#x202e; [label](https://example.test/&#27;]52;data)\n\n<a>\x1b[31m\u{202e}</a>\n\n![alt *text*](file:///tmp/example.jpg)";
        for row in format(source, 120, false, true).unwrap().rows {
            let text = without_sgr(&row.emit(true, &Theme::Terminal));
            assert_eq!(text, row.emit(false, &Theme::Terminal));
            assert!(
                !text.chars().any(|c| c.is_control()
                    || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
            );
        }
        let text = plain(source, 120, false).join("\n");
        assert!(text.contains("label (https://example.test/"));
        assert!(text.contains("[image: alt text] (file:///tmp/example.jpg)"));
    }

    #[test]
    fn human_requests_keep_source_list_markers_and_backslash_escapes() {
        let source = "3) first\n7) second\n\n+ item\n\nEscaped \\*literal\\* and \\[bracket\\]";
        let human = plain(source, 80, true).join("\n");
        assert!(human.contains("3) first") && human.contains("7) second"));
        assert!(human.contains("+ item"));
        // Paired bracket delimiters are mathematical syntax, as in Pi.
        assert!(human.contains("\\*literal\\*") && human.contains("and bracket"));
        let assistant = plain(source, 80, false).join("\n");
        assert!(assistant.contains("3. first") && assistant.contains("4. second"));
        assert!(assistant.contains("- item") && assistant.contains("*literal*"));
        for c in (0_u8..=127).filter(u8::is_ascii_punctuation) {
            let source = format!("\\{}x\\{}", char::from(c), char::from(c));
            assert_eq!(plain(&source, 80, true).join("\n"), source);
        }
    }

    #[test]
    fn nested_lists_tasks_quotes_and_fenced_code_have_stable_structure() {
        let source = "- [x] outer\n  - inner\n\n> **quoted**\n>\n> ```rust\n> let x = \"**literal**\";\n> ```";
        let text = plain(source, 80, false).join("\n");
        assert!(text.contains("- [x] outer"));
        assert!(text.contains("    - inner"));
        assert!(text.contains("│ quoted"));
        assert!(text.contains("│ ```rust"));
        assert!(text.contains("│   let x = \"**literal**\";"));
        assert!(text.contains("│ ```"));
    }

    #[test]
    fn table_reflow_and_narrow_raw_fallback_keep_every_value() {
        let source = "| Name | Score |\n| :--- | ---: |\n| Ada | 12 |\n| Grace | 345 |";
        for width in 1..=80 {
            let rows = plain(source, width, false);
            assert!(rows.iter().all(|r| r.width() <= width));
            let joined = rows.join("");
            if width < 9 {
                let joined: String = joined.chars().filter(|c| !c.is_whitespace()).collect();
                assert_eq!(
                    joined,
                    source
                        .chars()
                        .filter(|c| !c.is_whitespace())
                        .collect::<String>()
                );
            } else {
                let mut columns = [String::new(), String::new()];
                for row in &rows {
                    if row.contains('─') {
                        continue;
                    }
                    for (i, cell) in row.split('│').skip(1).take(2).enumerate() {
                        columns[i].push_str(cell.trim());
                    }
                }
                assert_eq!(columns, ["NameAdaGrace", "Score12345"]);
            }
        }
        let rows = plain(source, 80, false);
        assert_eq!(rows[1], "│ Name  │ Score │");
        assert_eq!(rows[3], "│ Ada   │ 12    │");
        assert!(plain(source, 8, false).join(" ").contains("Name"));
    }

    #[test]
    fn inline_cdata_keeps_markdown_literal_past_nonclosing_brackets() {
        for source in [
            "before <![CDATA[one ]> **literal** ]]> after",
            "before <![CDATA[one ] x **literal** ]]> after",
            "before <![CDATA[one ]] x **literal** ]]> after",
        ] {
            assert_eq!(plain(source, 200, false).join("\n"), source);
        }
    }

    #[test]
    fn reference_label_bound_counts_ascii_and_unicode_characters() {
        for (label, expected) in [("x".repeat(1000), false), ("é".repeat(999), true)] {
            let source = format!("[shown][{label}]\n\n[{label}]: https://labels.example/result");
            let rows = plain(&source, 160, false);
            let resolved = rows
                .first()
                .is_some_and(|row| row == "shown (https://labels.example/result)");
            assert_eq!(resolved, expected);
        }
    }

    #[test]
    fn links_reference_links_autolinks_and_images_keep_visible_destinations() {
        let source = "[label][ref] <https://example.test/> <user@example.test> ![image](relative.jpg)\n\n[ref]: https://example.test/path";
        let joined = plain(source, 200, false).join("\n");
        assert_eq!(
            joined,
            "label (https://example.test/path) https://example.test/ user@example.test [image: image] (relative.jpg)"
        );
    }

    #[test]
    fn nesting_rows_and_reference_expansion_have_finite_formatting_limits() {
        assert!(
            format(
                &format!("{}text", "> ".repeat(MAX_DEPTH + 1)),
                80,
                false,
                false
            )
            .is_none()
        );
        assert!(format(&"x".repeat(MAX_ROWS + 1), 1, false, false).is_none());
        let source = format!(
            "{}\n\n[x]: https://example.test/{}",
            "[x] ".repeat(1000),
            "a".repeat(32_000)
        );
        assert!(source.len() < 100_000);
        // The pinned parser limits expanded reference destinations itself.
        let expanded: usize = Parser::new(&source)
            .filter_map(|event| match event {
                Event::Start(Tag::Link { dest_url, .. }) => Some(dest_url.len()),
                _ => None,
            })
            .sum();
        assert!(expanded > 0 && expanded <= source.len().max(100_000) + 33_000);
        let rendered = format(&source, 80, false, false).unwrap();
        assert!(rendered.rows.len() <= MAX_ROWS);
    }
}
