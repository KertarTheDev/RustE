//! Terminal Unicode mathematics ported from Pi 0.85.1, MIT licensed.
//! Original source, notices and comparison corpus are pinned in Pi-reference.json.
//! This module formats text only; an unsupported expression returns its caller to
//! the exact source spelling. No external renderer or runtime dependency is used.
mod tables;
use tables::*;
use unicode_width::UnicodeWidthStr;

const MAX_SOURCE: usize = 65_536;
const MAX_DEPTH: usize = 64;
const MAX_NODES: usize = 4096;
const MAX_WORK: usize = 1024 * 1024;
const START: char = '\u{f0000}';
const END: char = '\u{f0001}';
const PROTECTED: char = '\u{f0002}';
const OP_START: char = '\u{f0004}';
const OP_END: char = '\u{f0005}';

fn lookup<'a>(table: &'a [(&str, &str)], key: &str) -> Option<&'a str> {
    table.iter().find_map(|(k, v)| (*k == key).then_some(*v))
}
fn space(c: char) -> bool {
    matches!(c, '\t'..='\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}'
        | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}
fn trim(s: &str) -> &str {
    s.trim_matches(space)
}
fn letters_numbers(c: char) -> bool {
    c.is_alphabetic() || c.is_numeric()
}
fn normalize(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        if c == OP_START {
            if out
                .chars()
                .last()
                .is_some_and(|c| letters_numbers(c) || matches!(c, ')' | ']' | '}' | END))
            {
                out.push(' ');
            }
        } else if c == OP_END {
            if chars
                .peek()
                .is_some_and(|c| letters_numbers(*c) || matches!(*c, '√' | START))
            {
                out.push(' ');
            }
        } else {
            out.push(c);
        }
    }
    let lines: Vec<_> = out
        .split('\n')
        .map(|line| {
            let mut out = String::new();
            let mut previous = false;
            for c in line.chars() {
                if matches!(c, ' ' | '\t') {
                    if !previous {
                        out.push(' ');
                    }
                    previous = true;
                } else {
                    out.push(c);
                    previous = false;
                }
            }
            trim(&out).to_owned()
        })
        .collect();
    trim(&lines.join("\n")).to_owned()
}
fn replace_chars(value: &str, table: &[(&str, &str)]) -> Option<String> {
    value
        .chars()
        .map(|c| lookup(table, c.encode_utf8(&mut [0; 4])).map(str::to_owned))
        .collect()
}
fn script(value: &str, sub: bool) -> String {
    let value = trim(value);
    let chars: Vec<_> = value.chars().collect();
    let compact: String = chars
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            if space(*c) {
                let before = chars[..i].iter().rev().find(|c| !space(**c));
                let after = chars[i + 1..].iter().find(|c| !space(**c));
                if before.is_some_and(|c| matches!(c, '=' | '+' | '-'))
                    || after.is_some_and(|c| matches!(c, '=' | '+' | '-'))
                {
                    return None;
                }
            }
            Some(*c)
        })
        .collect();
    if let Some(value) = replace_chars(&compact, if sub { SUBSCRIPTS } else { SUPERSCRIPTS }) {
        return value;
    }
    let prefix = if sub { '_' } else { '^' };
    if value.chars().count() == 1
        || (sub && !value.is_empty() && value.bytes().all(|b| b.is_ascii_alphabetic()))
    {
        format!("{prefix}{value}")
    } else {
        format!("{prefix}({value})")
    }
}
fn fraction(numerator: &str, denominator: &str) -> String {
    let numerator = trim(numerator);
    let denominator = trim(denominator);
    let simple_n =
        !numerator.is_empty() && numerator.chars().all(|c| letters_numbers(c) || c == '.');
    let simple_d = (!denominator.is_empty()
        && denominator.chars().all(|c| c.is_numeric() || c == '.'))
        || denominator.chars().count() == 1;
    format!(
        "{}/{}",
        if simple_n {
            numerator.to_owned()
        } else {
            format!("({numerator})")
        },
        if simple_d {
            denominator.to_owned()
        } else {
            format!("({denominator})")
        }
    )
}
fn root(value: &str, symbol: &str) -> String {
    let value = trim(value);
    if !value.is_empty() && value.chars().all(|c| letters_numbers(c) || c == '.') {
        format!("{symbol}{value}")
    } else {
        format!("{symbol}({value})")
    }
}

#[derive(Clone)]
enum LayoutNode {
    Fraction(String, String),
    Operator(String, Option<String>, Option<String>),
    Matrix(Vec<String>),
}
struct Layout {
    lines: Vec<String>,
    width: usize,
    baseline: usize,
}
fn pad(line: &str, width: usize, centered: bool) -> Option<String> {
    let padding = width.saturating_sub(line.width());
    if padding + line.len() > MAX_WORK {
        return None;
    }
    let left = if centered { padding / 2 } else { 0 };
    Some(format!(
        "{}{line}{}",
        " ".repeat(left),
        " ".repeat(padding - left)
    ))
}
fn join(layouts: &[Layout]) -> Option<Layout> {
    let baseline = layouts.iter().map(|l| l.baseline).max().unwrap_or(0);
    let below = layouts
        .iter()
        .map(|l| l.lines.len().saturating_sub(l.baseline + 1))
        .max()
        .unwrap_or(0);
    let width: usize = layouts.iter().map(|l| l.width).sum();
    if width.saturating_mul(baseline + below + 1).saturating_mul(4) > MAX_WORK {
        return None;
    }
    let mut lines = Vec::new();
    for row in 0..=baseline + below {
        let mut line = String::new();
        for layout in layouts {
            let source_row = (row + layout.baseline).checked_sub(baseline);
            line.push_str(&pad(
                source_row
                    .and_then(|n| layout.lines.get(n))
                    .map_or("", String::as_str),
                layout.width,
                false,
            )?);
        }
        lines.push(line.trim_end_matches(space).to_owned());
    }
    Some(Layout {
        lines,
        width,
        baseline,
    })
}
fn text_layout(text: String) -> Layout {
    let width = text.width();
    Layout {
        lines: vec![text],
        width,
        baseline: 0,
    }
}
fn render_layout(source: &str, nodes: &[LayoutNode], depth: usize) -> Option<Layout> {
    if depth > MAX_DEPTH {
        return None;
    }
    let mut rendered = Vec::new();
    let mut baseline = 0;
    for source_line in source.split('\n') {
        let mut layouts = Vec::new();
        let mut position = 0;
        let mut previous_matrix = false;
        while let Some(start) = source_line[position..].find(START).map(|n| n + position) {
            let number = start + START.len_utf8();
            let end = source_line[number..].find(END)? + number;
            let index = source_line[number..end].parse::<usize>().ok()?;
            let node = nodes.get(index)?;
            let matrix = matches!(node, LayoutNode::Matrix(_));
            if start > position {
                let sliced = &source_line[position..start];
                let trimmed = (if previous_matrix || position > 0 {
                    sliced.trim_start_matches(space)
                } else {
                    sliced
                })
                .trim_end_matches(space);
                let leading = previous_matrix && sliced.chars().next().is_some_and(space);
                let trailing = matrix && sliced.chars().last().is_some_and(space);
                let text = if !trimmed.is_empty() {
                    format!(
                        "{}{trimmed}{}",
                        if leading { " " } else { "" },
                        if trailing { " " } else { "" }
                    )
                } else if leading || trailing {
                    " ".to_owned()
                } else {
                    String::new()
                };
                layouts.push(text_layout(text));
            }
            let layout = match node {
                LayoutNode::Fraction(n, d) => {
                    let n = render_layout(n, nodes, depth + 1)?;
                    let d = render_layout(d, nodes, depth + 1)?;
                    let width = n.width.max(d.width).max(1) + 2;
                    let mut lines = Vec::new();
                    for line in &n.lines {
                        lines.push(pad(line, width, true)?);
                    }
                    if width > MAX_WORK / 4 {
                        return None;
                    }
                    lines.push(format!(" {} ", "─".repeat(width - 2)));
                    for line in &d.lines {
                        lines.push(pad(line, width, true)?);
                    }
                    Layout {
                        lines,
                        width,
                        baseline: n.lines.len(),
                    }
                }
                LayoutNode::Operator(operator, lower, upper) => {
                    let width = operator
                        .width()
                        .max(lower.as_ref().map_or(0, |s| s.width()))
                        .max(upper.as_ref().map_or(0, |s| s.width()));
                    let mut lines = Vec::new();
                    if let Some(upper) = upper {
                        lines.push(format!("{} ", pad(upper, width, true)?));
                    }
                    lines.push(format!("{} ", pad(operator, width, true)?));
                    if let Some(lower) = lower {
                        lines.push(format!("{} ", pad(lower, width, true)?));
                    }
                    Layout {
                        lines,
                        width: width + 1,
                        baseline: usize::from(upper.is_some()),
                    }
                }
                LayoutNode::Matrix(lines) => {
                    let width = lines.iter().map(|s| s.width()).max().unwrap_or(0);
                    Layout {
                        lines: lines
                            .iter()
                            .map(|s| pad(s, width, false))
                            .collect::<Option<_>>()?,
                        width,
                        baseline: 0,
                    }
                }
            };
            layouts.push(layout);
            position = end + END.len_utf8();
            previous_matrix = matrix;
        }
        if position < source_line.len() {
            let sliced = &source_line[position..];
            let trimmed = if position > 0 {
                sliced.trim_start_matches(space)
            } else {
                sliced
            };
            layouts.push(text_layout(format!(
                "{}{trimmed}",
                if previous_matrix && sliced.chars().next().is_some_and(space) {
                    " "
                } else {
                    ""
                }
            )));
        }
        let line = join(&layouts)?;
        if rendered.is_empty() {
            baseline = line.baseline;
        }
        rendered.extend(line.lines);
        if rendered.len() > MAX_NODES || rendered.iter().map(String::len).sum::<usize>() > MAX_WORK
        {
            return None;
        }
    }
    let width = rendered.iter().map(|s| s.width()).max().unwrap_or(0);
    Some(Layout {
        lines: rendered,
        width,
        baseline,
    })
}

struct Parser<'a, 'b> {
    source: &'a str,
    at: usize,
    nodes: &'b mut Vec<LayoutNode>,
    display: bool,
    supported: bool,
    stack_fractions: bool,
    depth: usize,
}
impl<'a, 'b> Parser<'a, 'b> {
    fn new(source: &'a str, nodes: &'b mut Vec<LayoutNode>, display: bool, depth: usize) -> Self {
        Self {
            source,
            at: 0,
            nodes,
            display,
            supported: depth <= MAX_DEPTH,
            stack_fractions: true,
            depth,
        }
    }
    fn peek(&self) -> Option<char> {
        self.source[self.at..].chars().next()
    }
    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.at += c.len_utf8();
        Some(c)
    }
    fn render(mut self) -> Option<String> {
        let out = self.sequence(None);
        (self.supported && self.at == self.source.len() && out.len() <= MAX_WORK)
            .then(|| normalize(&out))
    }
    fn marker(&mut self, node: LayoutNode) -> String {
        if self.nodes.len() >= MAX_NODES {
            self.supported = false;
            return String::new();
        }
        let index = self.nodes.len();
        self.nodes.push(node);
        format!("{START}{index}{END}")
    }
    fn sequence(&mut self, end: Option<char>) -> String {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            self.supported = false;
            self.depth -= 1;
            return String::new();
        }
        let mut out = String::new();
        while self.supported {
            let Some(c) = self.peek() else { break };
            if Some(c) == end {
                self.bump();
                self.depth -= 1;
                return out;
            }
            match c {
                '}' => {
                    self.supported = false;
                    break;
                }
                '{' => {
                    self.bump();
                    out.push_str(&self.sequence(Some('}')));
                }
                '\\' => {
                    let command = self.command();
                    if command == "\0" {
                        out.truncate(out.trim_end_matches(space).len());
                        if out.ends_with(OP_END) {
                            out.pop();
                        }
                    } else {
                        out.push_str(&command);
                    }
                }
                '^' | '_' => {
                    self.bump();
                    out.truncate(out.trim_end_matches(space).len());
                    let value = script(&self.argument(false), c == '_');
                    if out.ends_with(OP_END) {
                        out.pop();
                        out.push_str(&value);
                        out.push(OP_END);
                    } else {
                        out.push_str(&value);
                    }
                }
                c if space(c) => {
                    while self.peek().is_some_and(space) {
                        self.bump();
                    }
                    out.push(' ');
                }
                '=' | '<' | '>' => {
                    out.truncate(out.trim_end_matches(space).len());
                    out.push(' ');
                    out.push(c);
                    out.push(' ');
                    self.bump();
                }
                '&' => {
                    self.bump();
                }
                '~' => {
                    self.bump();
                    out.push(' ');
                }
                '.' => {
                    let index = out
                        .strip_suffix(END)
                        .and_then(|s| s.rsplit_once(START))
                        .and_then(|(_, s)| s.parse::<usize>().ok());
                    if let Some(LayoutNode::Matrix(lines)) =
                        index.and_then(|i| self.nodes.get_mut(i))
                    {
                        if let Some(last) = lines.last_mut() {
                            last.push('.');
                        }
                    } else {
                        out.push(c);
                    }
                    self.bump();
                }
                _ => {
                    out.push(c);
                    self.bump();
                }
            }
            if out.len() > MAX_WORK {
                self.supported = false;
            }
        }
        if end.is_some() {
            self.supported = false;
        }
        self.depth -= 1;
        out
    }
    fn command(&mut self) -> String {
        self.bump();
        let Some(first) = self.peek() else {
            self.supported = false;
            return String::new();
        };
        if matches!(first, '\n' | '\r') {
            self.bump();
            if first == '\r' && self.peek() == Some('\n') {
                self.bump();
            }
            return " ".to_owned();
        }
        let start = self.at;
        if first.is_ascii_alphabetic() {
            while self.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
                self.bump();
            }
        } else {
            self.bump();
        }
        let command = &self.source[start..self.at];
        if command == "\\" {
            return "\n".into();
        }
        if SPACING_COMMANDS.contains(&command) {
            return " ".into();
        }
        if NEGATIVE_SPACING_COMMANDS.contains(&command) {
            return "\0".into();
        }
        if IGNORED_COMMANDS.contains(&command) || SIZE_COMMANDS.contains(&command) {
            return String::new();
        }
        if matches!(command, "{" | "}" | "$" | "%" | "#" | "_" | "&") {
            return command.to_owned();
        }
        if command == "|" {
            return "‖".into();
        }
        if command == "not" {
            let value = self.argument(false);
            let value = trim(&value);
            if let Some(negated) = lookup(NEGATED_SYMBOLS, value) {
                return format!(" {negated} ");
            }
            let mut chars = value.chars();
            let Some(first) = chars.next() else {
                self.supported = false;
                return String::new();
            };
            return format!(" {first}\u{338}{} ", chars.as_str());
        }
        if LIMIT_OPERATORS.contains(&command) {
            return self.operator(command, true, true, true);
        }
        if let Some(symbol) = lookup(SYMBOLS, command) {
            if DISPLAY_LIMIT_SYMBOLS.contains(&command) {
                return self.operator(symbol, false, true, false);
            }
            return if matches!(command, "cdot" | "times") || RELATION_COMMANDS.contains(&command) {
                format!(" {symbol} ")
            } else {
                symbol.to_owned()
            };
        }
        if NAMED_OPERATORS.contains(&command) {
            return format!("{OP_START}{command}{OP_END}");
        }
        if matches!(command, "left" | "middle" | "right") {
            if self.peek() == Some('.') {
                self.bump();
            }
            return String::new();
        }
        if matches!(command, "frac" | "dfrac" | "tfrac") {
            let stack = self.display && self.stack_fractions && command != "tfrac";
            let numerator = self.argument(!stack);
            let denominator = self.argument(!stack);
            return if stack {
                self.marker(LayoutNode::Fraction(
                    normalize(&numerator),
                    normalize(&denominator),
                ))
            } else {
                fraction(&numerator, &denominator)
            };
        }
        if command == "sqrt" {
            let degree = self.optional().map(|s| trim(&s).to_owned());
            let value = self.argument(true);
            return match degree.as_deref() {
                None | Some("2") => root(&value, "√"),
                Some("3") => root(&value, "∛"),
                Some("4") => root(&value, "∜"),
                Some(degree) => format!("{}{}", script(degree, false), root(&value, "√")),
            };
        }
        if matches!(command, "boxed" | "fbox") {
            return format!("[{}]", trim(&self.argument(true)));
        }
        if matches!(command, "binom" | "dbinom" | "tbinom") {
            let top = self.argument(true);
            let bottom = self.argument(true);
            return format!("({top} choose {bottom})");
        }
        if let Some(accent) = lookup(ACCENTS, command) {
            let value = self.argument(true);
            return if value.chars().count() == 1 {
                format!("{value}{accent}")
            } else {
                format!("{command}({value})")
            };
        }
        if command == "mathbb" {
            return self
                .argument(true)
                .chars()
                .map(|c| {
                    lookup(BLACKBOARD, c.encode_utf8(&mut [0; 4]))
                        .map_or_else(|| c.to_string(), str::to_owned)
                })
                .collect();
        }
        if command == "operatorname" {
            let starred = self.peek() == Some('*');
            if starred {
                self.bump();
            }
            let operator = normalize(&self.argument(true));
            return self.operator(trim(&operator), true, starred, true);
        }
        if matches!(command, "mod" | "bmod") {
            return " mod ".into();
        }
        if matches!(command, "pmod" | "pod") {
            let value = self.argument(true);
            return format!(
                " ({}{})",
                if command == "pmod" { "mod " } else { "" },
                trim(&value)
            );
        }
        if matches!(command, "overset" | "stackrel" | "underset") {
            let overlay = self.argument(true);
            let value = self.argument(true);
            return format!(
                "{}{}",
                trim(&value),
                script(&overlay, command == "underset")
            );
        }
        if PLAIN_WRAPPERS.contains(&command) {
            let value = self.argument(true);
            return if command.starts_with("text") || command == "mbox" {
                value
            } else {
                trim(&value).to_owned()
            };
        }
        if command == "begin" {
            return self.environment();
        }
        self.supported = false;
        format!("\\{command}")
    }
    fn operator(
        &mut self,
        operator: &str,
        bracket: bool,
        display_limits: bool,
        spaced: bool,
    ) -> String {
        let mut limits = display_limits;
        let modifier_start = self.at
            + self.source[self.at..]
                .bytes()
                .take_while(|b| matches!(b, b' ' | b'\t'))
                .count();
        for (modifier, value) in [("\\limits", true), ("\\nolimits", false)] {
            if self.source[modifier_start..].starts_with(modifier)
                && !self.source[modifier_start + modifier.len()..]
                    .starts_with(|c: char| c.is_ascii_alphabetic())
            {
                self.at = modifier_start + modifier.len();
                limits = value;
                break;
            }
        }
        let mut lower = None;
        let mut upper = None;
        loop {
            let start = self.at
                + self.source[self.at..]
                    .bytes()
                    .take_while(|b| matches!(b, b' ' | b'\t'))
                    .count();
            let kind = self.source[start..].chars().next();
            if !matches!(kind, Some('_' | '^')) {
                break;
            }
            self.at = start + 1;
            let value = normalize(&self.argument(false)).replace(' ', "");
            let target = if kind == Some('_') {
                &mut lower
            } else {
                &mut upper
            };
            if target.is_some() {
                self.supported = false;
            }
            *target = Some(value);
        }
        if self.display && limits && (lower.is_some() || upper.is_some()) {
            return self.marker(LayoutNode::Operator(operator.to_owned(), lower, upper));
        }
        let mut out = operator.to_owned();
        if let Some(lower) = lower {
            out.push_str(&if bracket {
                format!("[{lower}]")
            } else {
                script(&lower, true)
            });
        }
        if let Some(upper) = upper {
            out.push_str(&script(&upper, false));
        }
        if spaced { format!(" {out} ") } else { out }
    }
    fn argument(&mut self, stack: bool) -> String {
        let previous = self.stack_fractions;
        self.stack_fractions &= stack;
        while self.peek().is_some_and(space) {
            self.bump();
        }
        let value = match self.peek() {
            Some('{') => {
                self.bump();
                self.sequence(Some('}'))
            }
            Some('\\') => self.command(),
            Some(_) => self.bump().unwrap().to_string(),
            None => {
                self.supported = false;
                String::new()
            }
        };
        self.stack_fractions = previous;
        value
    }
    fn optional(&mut self) -> Option<String> {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.bump();
        }
        if self.peek() != Some('[') {
            return None;
        }
        let Some(end) = self.source[self.at + 1..]
            .find(']')
            .map(|n| n + self.at + 1)
        else {
            self.supported = false;
            return None;
        };
        let value = &self.source[self.at + 1..end];
        self.at = end + 1;
        Some(self.nested(value, true))
    }
    fn raw_group(&mut self) -> Option<&'a str> {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.bump();
        }
        if self.bump() != Some('{') {
            self.supported = false;
            return None;
        }
        let start = self.at;
        let mut depth = 1;
        while let Some(c) = self.bump() {
            match c {
                '\\' => {
                    self.bump();
                }
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return Some(&self.source[start..self.at - 1]);
            }
            if depth > MAX_DEPTH {
                break;
            }
        }
        self.supported = false;
        None
    }
    fn nested(&mut self, source: &str, stack: bool) -> String {
        match Parser::new(source, self.nodes, self.display && stack, self.depth + 1).render() {
            Some(rendered) => rendered,
            None => {
                self.supported = false;
                source.to_owned()
            }
        }
    }
    fn environment(&mut self) -> String {
        let Some(environment) = self.raw_group() else {
            return String::new();
        };
        if environment.is_empty() {
            return String::new();
        }
        let marker = format!("\\end{{{environment}}}");
        let Some(end) = self.source[self.at..].find(&marker).map(|n| n + self.at) else {
            self.supported = false;
            return String::new();
        };
        let body = &self.source[self.at..end];
        self.at = end + marker.len();
        if matches!(environment, "equation" | "equation*" | "displaymath") {
            return trim(&self.nested(body, true)).to_owned();
        }
        if [
            "aligned",
            "align",
            "align*",
            "alignedat",
            "alignat",
            "alignat*",
            "gather",
            "gathered",
            "multline",
            "multline*",
            "split",
        ]
        .contains(&environment)
        {
            let aligned_at = ["alignedat", "alignat", "alignat*"].contains(&environment);
            let rows = split_rows(if aligned_at {
                strip_configuration(body)
            } else {
                body
            });
            let mut rendered = Vec::new();
            for row in rows {
                let cells: Vec<_> = row.split('&').collect();
                let source = if aligned_at {
                    cells
                        .chunks(2)
                        .map(|c| c.concat())
                        .collect::<Vec<_>>()
                        .join(" ")
                } else {
                    cells.concat()
                };
                let value = self.nested(&source, true);
                let value = trim(&value);
                if !value.is_empty() {
                    rendered.push(value.to_owned());
                }
            }
            return rendered.join("\n");
        }
        if matches!(environment, "cases" | "cases*") {
            let mut rows = Vec::new();
            for row in split_rows(body) {
                let cells: Vec<_> = row
                    .split('&')
                    .map(|cell| trim(&self.nested(cell, false)).to_owned())
                    .collect();
                if cells.iter().any(|s| !s.is_empty()) {
                    rows.push(cells);
                }
            }
            return rows
                .iter()
                .enumerate()
                .map(|(i, cells)| {
                    let value = cells
                        .first()
                        .map_or("", String::as_str)
                        .trim_end_matches(space)
                        .trim_end_matches(',');
                    let condition = cells.get(1).map_or("", String::as_str);
                    let delimiter = if i == 0 {
                        "⎧"
                    } else if i == rows.len() - 1 {
                        "⎩"
                    } else {
                        "⎨"
                    };
                    let lower = condition.to_ascii_lowercase();
                    let natural = ["if", "when", "for", "otherwise"].iter().any(|word| {
                        lower.strip_prefix(word).is_some_and(|s| {
                            !s.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
                        })
                    });
                    format!(
                        "{delimiter} {value}{}{}",
                        if condition.is_empty() {
                            ""
                        } else if natural {
                            " "
                        } else {
                            " if "
                        },
                        condition
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
        }
        if [
            "array",
            "matrix",
            "smallmatrix",
            "pmatrix",
            "bmatrix",
            "Bmatrix",
            "vmatrix",
            "Vmatrix",
        ]
        .contains(&environment)
        {
            return self.matrix(
                environment,
                if environment == "array" {
                    strip_configuration(body)
                } else {
                    body
                },
            );
        }
        self.supported = false;
        body.to_owned()
    }
    fn matrix(&mut self, environment: &str, body: &str) -> String {
        let mut matrix = Vec::new();
        let mut cell_count = 0;
        for row in split_rows(body) {
            let cells: Vec<_> = row
                .split('&')
                .map(|s| trim(&self.nested(s, false)).to_owned())
                .collect();
            cell_count += cells.len();
            if cell_count > MAX_NODES {
                self.supported = false;
                return String::new();
            }
            if cells.iter().any(|s| !s.is_empty()) {
                matrix.push(cells);
            }
        }
        let columns = matrix.iter().map(Vec::len).max().unwrap_or(0);
        let widths: Vec<_> = (0..columns)
            .map(|i| {
                matrix
                    .iter()
                    .filter_map(|row| row.get(i))
                    .map(|s| s.width())
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        if widths
            .iter()
            .sum::<usize>()
            .saturating_mul(matrix.len())
            .saturating_mul(4)
            > MAX_WORK
        {
            self.supported = false;
            return String::new();
        }
        let mut lines = Vec::new();
        for (i, row) in matrix.iter().enumerate() {
            let line = (0..columns)
                .map(|column| {
                    let cell = row.get(column).map_or("", String::as_str);
                    format!(
                        "{cell}{}",
                        PROTECTED
                            .to_string()
                            .repeat(widths[column].saturating_sub(cell.width()))
                    )
                })
                .collect::<Vec<_>>()
                .join(" │ ");
            let delimiter = match environment {
                "pmatrix" => Some(["⎛", "⎞", "⎜", "⎟", "⎝", "⎠"]),
                "bmatrix" => Some(["⎡", "⎤", "⎢", "⎥", "⎣", "⎦"]),
                "Bmatrix" => Some(["⎧", "⎫", "⎨", "⎬", "⎩", "⎭"]),
                "vmatrix" => Some(["│"; 6]),
                "Vmatrix" => Some(["║"; 6]),
                _ => None,
            };
            lines.push(if let Some(d) = delimiter {
                let at = if i == 0 {
                    0
                } else if i == matrix.len() - 1 {
                    4
                } else {
                    2
                };
                format!("{} {line} {}", d[at], d[at + 1])
            } else {
                line
            });
        }
        if lines.len() <= 1 {
            lines.pop().unwrap_or_default()
        } else {
            self.marker(LayoutNode::Matrix(lines))
        }
    }
}
fn strip_configuration(source: &str) -> &str {
    let trimmed = source.trim_start_matches(space);
    if let Some(rest) = trimmed.strip_prefix('{')
        && let Some(end) = rest.find('}')
    {
        return &rest[end + 1..];
    }
    source
}
fn split_rows(source: &str) -> Vec<&str> {
    let mut result = Vec::new();
    let mut from = 0;
    while let Some(end) = source[from..].find("\\\\").map(|n| n + from) {
        result.push(&source[from..end]);
        from = end + 2;
        if source[from..].starts_with('[')
            && let Some(end) = source[from..].find(']')
            && !source[from..from + end].contains('\n')
        {
            from += end + 1;
        }
    }
    result.push(&source[from..]);
    result
}

pub(crate) fn render(source: &str, display: bool) -> Option<String> {
    if source.len() > MAX_SOURCE
        || source
            .chars()
            .any(|c| matches!(c, START | END | PROTECTED | OP_START | OP_END))
    {
        return None;
    }
    let mut nodes = Vec::new();
    let rendered = Parser::new(source, &mut nodes, display, 0).render()?;
    if nodes.is_empty() {
        return Some(rendered.replace(PROTECTED, " "));
    }
    let layout = render_layout(&rendered, &nodes, 0)?;
    let indentation = layout
        .lines
        .iter()
        .filter(|line| !trim(line).is_empty())
        .map(|line| line.len() - line.trim_start_matches(space).len())
        .min()
        .unwrap_or(0);
    let out = layout
        .lines
        .iter()
        .map(|line| {
            line.get(indentation..)
                .unwrap_or("")
                .trim_end_matches(space)
        })
        .collect::<Vec<_>>()
        .join("\n");
    Some(out.trim_end_matches(space).replace(PROTECTED, " "))
}

#[cfg(test)]
mod tests {
    use super::*;
    include!("../tests/fixtures/pi_math_cases.rs");

    #[test]
    fn pinned_pi_math_corpus() {
        let mut mismatches = Vec::new();
        for (source, display, expected) in CASES {
            let actual = render(source, *display);
            if actual.as_deref() != *expected {
                mismatches.push((source, display, actual, expected));
            }
        }
        assert!(mismatches.is_empty(), "Pi math mismatches: {mismatches:?}");
    }
}
