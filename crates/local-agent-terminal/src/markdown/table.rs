//! Table layout adapted from Pi's MIT-licensed Markdown component at the
//! revision in LICENSES/Pi-reference.json. Parsing/styles remain native.
use super::{Kind, Line, MAX_ROWS, Node, Renderer, Style};
use pulldown_cmark::{Alignment, Tag};
use unicode_width::UnicodeWidthStr;
mod cjk;
mod wrap;
use wrap::wrap;

// Pi splits words with ECMAScript /\s+/. In particular FEFF is a separator.
fn word_space(c: char) -> bool {
    matches!(c, '\u{9}'..='\u{d}' | ' ' | '\u{a0}' | '\u{1680}'
        | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}'
        | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

fn column_widths(cells: &[Vec<Line>], columns: usize, available: usize) -> Vec<usize> {
    let mut natural = vec![0; columns];
    let mut words = vec![1; columns];
    for row in cells {
        for (i, cell) in row.iter().take(columns).enumerate() {
            let text = cell.plain();
            natural[i] = natural[i].max(text.width());
            words[i] = words[i].max(
                text.split(word_space)
                    .map(str::width)
                    .max()
                    .unwrap_or(0)
                    .min(30),
            );
        }
    }
    let mut minimum = words.clone();
    if minimum.iter().sum::<usize>() > available {
        let remaining = available - columns;
        let weight: usize = words.iter().map(|w| w - 1).sum();
        minimum = words
            .iter()
            .map(|w| {
                1 + if weight > 0 {
                    (((w - 1) as f64 / weight as f64) * remaining as f64).floor() as usize
                } else {
                    0
                }
            })
            .collect();
        let leftover = available.saturating_sub(minimum.iter().sum());
        for size in minimum.iter_mut().take(leftover) {
            *size += 1;
        }
    }
    if natural.iter().sum::<usize>() <= available {
        return natural
            .iter()
            .zip(minimum)
            .map(|(n, m)| (*n).max(m))
            .collect();
    }
    let growth: usize = natural
        .iter()
        .zip(&minimum)
        .map(|(n, m)| n.saturating_sub(*m))
        .sum();
    let extra = available.saturating_sub(minimum.iter().sum());
    let mut widths: Vec<_> = natural
        .iter()
        .zip(&minimum)
        .map(|(n, m)| {
            m + if growth > 0 {
                ((n.saturating_sub(*m) as f64 / growth as f64) * extra as f64).floor() as usize
            } else {
                0
            }
        })
        .collect();
    let mut remaining = available.saturating_sub(widths.iter().sum());
    while remaining > 0 {
        let before = remaining;
        for (size, natural) in widths.iter_mut().zip(&natural) {
            if remaining > 0 && *size < *natural {
                *size += 1;
                remaining -= 1;
            }
        }
        if before == remaining {
            break;
        }
    }
    widths
}

impl Renderer<'_> {
    fn table_border(
        &mut self,
        widths: &[usize],
        ends: (&str, &str, &str),
        style: Style,
    ) -> Option<Line> {
        let mut line = self.budget.text(ends.0, style.with(Style::DIM))?;
        for (i, width) in widths.iter().enumerate() {
            if i > 0 {
                line.extend(self.budget.text(ends.1, style.with(Style::DIM))?);
            }
            line.extend(
                self.budget
                    .text(&"─".repeat(*width), style.with(Style::DIM))?,
            );
        }
        line.extend(self.budget.text(ends.2, style.with(Style::DIM))?);
        Some(line)
    }

    fn raw_table(&mut self, node: &Node<'_>, style: Style) -> Option<Line> {
        let raw = self
            .math
            .restore_raw(self.source.get(node.range.clone())?)?;
        let line_start = self.source[..node.range.start]
            .rfind('\n')
            .map_or(0, |i| i + 1);
        let prefix = &self.source[line_start..node.range.start];
        let quotes = prefix.chars().filter(|c| *c == '>').count();
        let indent = prefix.rsplit_once('>').map_or(prefix, |(_, after)| {
            after.strip_prefix(' ').unwrap_or(after)
        });
        let indent = indent.chars().map(|_| ' ').collect::<String>();
        let raw = raw
            .split('\n')
            .enumerate()
            .map(|(i, line)| {
                if i == 0 {
                    return line;
                }
                let mut rest = line;
                for _ in 0..quotes {
                    let next = rest.trim_start_matches([' ', '\t']);
                    if let Some(next) = next.strip_prefix('>') {
                        rest = next.strip_prefix(' ').unwrap_or(next);
                    } else {
                        break;
                    }
                }
                rest.strip_prefix(&indent).unwrap_or(rest)
            })
            .collect::<Vec<_>>()
            .join("\n");
        self.budget.text(&raw, style)
    }

    pub(super) fn table(
        &mut self,
        node: &Node<'_>,
        align: &[Alignment],
        width: usize,
        style: Style,
    ) -> Option<Vec<Line>> {
        let columns = align.len();
        if columns == 0 {
            return None;
        }
        let overhead = columns.checked_mul(3)?.checked_add(1)?;
        let Some(available) = width.checked_sub(overhead).filter(|n| *n >= columns) else {
            return wrap(&self.raw_table(node, style)?, width);
        };
        let mut cells = Vec::new();
        for row in &node.children {
            let cell_style = if matches!(&row.kind, Kind::Element(Tag::TableHead)) {
                style.with(Style::BOLD)
            } else {
                style
            };
            cells.push(
                row.children
                    .iter()
                    .map(|cell| self.inline(&cell.children, cell_style))
                    .collect::<Option<Vec<_>>>()?,
            );
        }
        let widths = column_widths(&cells, columns, available);
        let mut rows = vec![self.table_border(&widths, ("┌─", "─┬─", "─┐"), style)?];
        for (row_index, row) in cells.iter().enumerate() {
            let empty = Line::default();
            let wrapped = (0..columns)
                .map(|i| wrap(row.get(i).unwrap_or(&empty), widths[i]))
                .collect::<Option<Vec<_>>>()?;
            let height = wrapped.iter().map(Vec::len).max().unwrap_or(1);
            for y in 0..height {
                let mut line = self.budget.text("│ ", style.with(Style::DIM))?;
                for i in 0..columns {
                    let cell = wrapped[i].get(y).cloned().unwrap_or_default();
                    let missing = widths[i].saturating_sub(cell.plain().width());
                    line.extend(cell);
                    line.extend(self.budget.text(
                        &" ".repeat(missing),
                        if row_index == 0 {
                            style.with(Style::BOLD)
                        } else {
                            style
                        },
                    )?);
                    line.extend(self.budget.text(
                        if i + 1 == columns { " │" } else { " │ " },
                        style.with(Style::DIM),
                    )?);
                }
                rows.push(line);
                if rows.len() > MAX_ROWS {
                    return None;
                }
            }
            if row_index + 1 < cells.len() || row_index == 0 {
                rows.push(self.table_border(&widths, ("├─", "─┼─", "─┤"), style)?);
            }
        }
        rows.push(self.table_border(&widths, ("└─", "─┴─", "─┘"), style)?);
        (rows.len() <= MAX_ROWS).then_some(rows)
    }
}
