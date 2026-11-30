//! Bounded display history with roles independent of untrusted message text.
//! This is a view of history, not a journal or a source of terminal input.
use crate::Theme;
use crate::editor::{safe, wrap};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::Mutex,
};
mod colors;
mod groups;
mod live;
mod presentation;
mod preview;
pub(crate) use live::Cancellation;
pub use presentation::Presentation;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

const MAX_BYTES: usize = 2 * 1024 * 1024;
const KEEP_BYTES: usize = 1024 * 1024;
const MAX_BLOCKS: usize = 4096;
const KEEP_BLOCKS: usize = 2048;
const MAX_BREAKS: usize = 16_384;
const KEEP_BREAKS: usize = 8192;

/// A role chosen by the trusted frontend, never inferred from message contents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
    Tool,
    Result,
    ToolError,
    History,
    Notice,
    Thinking,
    Diagnostic,
}
impl Role {
    fn label(self) -> &'static str {
        match self {
            Self::User => "You",
            Self::Assistant => "Assistant",
            Self::Tool => "Tool",
            Self::Result => "Result",
            Self::ToolError => "Tool error",
            Self::History => "History",
            Self::Notice => "",
            Self::Thinking => "Thinking",
            Self::Diagnostic => "Diagnostic",
        }
    }
    fn bit(self) -> u16 {
        1_u16 << (self as u32)
    }
}

#[derive(Clone)]
struct Block {
    role: Role,
    presentation: Presentation,
    text: String,
    breaks: usize,
    clipped: bool,
    group: Option<u64>,
    anchor: bool,
}

/// Ephemeral, sanitized display blocks. Trimming never changes saved history.
#[derive(Default)]
pub struct Transcript {
    blocks: VecDeque<Block>,
    bytes: usize,
    breaks: usize,
    streaming: bool,
    clipped: bool,
    revision: u64,
    collapsed_roles: u16,
    hidden_roles: u16,
    preview_lines: BTreeMap<u16, usize>,
    groups: BTreeMap<u64, usize>,
    annotations: BTreeMap<u64, Block>,
    display: Mutex<live::Display>,
    theme: Theme,
}
impl Transcript {
    /// Change presentation only. Pending frames from the old palette are
    /// cancelled; retained text, visibility and journal/model content stay exact.
    pub fn set_theme(&mut self, theme: Theme) {
        if self.theme != theme {
            self.theme = theme;
            self.changed();
        }
    }
    /// Render Markdown with palette SGR styles. Defaults format user, assistant
    /// and thinking blocks; other roles stay literal unless the frontend selects
    /// a presentation explicitly. Annotations always stay literal.
    /// Formatting limits fall back to the original literal view with a notice.
    pub fn render_markdown(&self, width: usize, color: bool) -> Vec<String> {
        let blocks = self.displayed();
        markdown(
            blocks.iter().map(|block| block.as_ref()),
            self.clipped,
            width,
            color.then_some(&self.theme),
            color,
            None,
            self.collapsed_roles,
        )
    }

    /// Render immediately with Markdown styles, then prepare exact syntax colors
    /// on a bounded worker. Poll `render_updates` to repaint completed colors.
    /// Source/width changes cancel and discard superseded snapshots.
    pub fn render_markdown_live(&self, width: usize, color: bool) -> Vec<String> {
        let width = width.max(1);
        let blocks = self.displayed();
        let fenced = color
            && blocks.iter().any(|block| {
                block.presentation.human().is_some()
                    && self.collapsed_roles & block.role.bit() == 0
                    && !block.clipped
                    && (block.text.contains("```") || block.text.contains("~~~"))
            });
        if !fenced {
            self.cancel_rendering();
            return markdown(
                blocks.iter().map(|block| block.as_ref()),
                self.clipped,
                width,
                color.then_some(&self.theme),
                false,
                None,
                self.collapsed_roles,
            );
        }
        let ready = self.display.lock().ok().and_then(|mut display| {
            display.render(
                live::Key {
                    revision: self.revision,
                    width,
                },
                || Snapshot {
                    blocks: blocks.iter().map(|block| block.as_ref().clone()).collect(),
                    clipped: self.clipped,
                    collapsed_roles: self.collapsed_roles,
                    theme: self.theme.clone(),
                },
            )
        });
        ready.unwrap_or_else(|| {
            markdown(
                blocks.iter().map(|block| block.as_ref()),
                self.clipped,
                width,
                Some(&self.theme),
                false,
                None,
                self.collapsed_roles,
            )
        })
    }

    /// Collapse a frontend-chosen role into a trusted label and hidden marker.
    /// Text remains in the bounded display buffer, including streamed fragments.
    /// This changes no journal or model context and survives `clear` for a new view.
    pub fn set_role_collapsed(&mut self, role: Role, collapsed: bool) {
        let next = if collapsed {
            self.collapsed_roles | role.bit()
        } else {
            self.collapsed_roles & !role.bit()
        };
        if next != self.collapsed_roles {
            self.collapsed_roles = next;
            self.changed();
        }
    }

    /// Collect a completed display snapshot. This does not change saved history.
    pub fn render_updates(&self) -> bool {
        self.display
            .lock()
            .is_ok_and(|mut display| display.updates())
    }

    /// Cancel pending display work, retaining transcript text and the idle worker.
    pub fn cancel_rendering(&self) {
        if let Ok(mut display) = self.display.lock() {
            display.cancel();
        }
    }

    fn changed(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.cancel_rendering();
    }
    /// Drop only this display view, including any unfinished display block.
    pub fn clear(&mut self) {
        self.blocks.clear();
        self.groups.clear();
        self.annotations.clear();
        self.bytes = 0;
        self.breaks = 0;
        self.streaming = false;
        self.clipped = false;
        self.changed();
    }

    /// Add one complete block, closing an earlier streamed block.
    pub fn push(&mut self, role: Role, text: &str) {
        self.push_block(role, text, None, false);
    }
    fn push_block(&mut self, role: Role, text: &str, group: Option<u64>, anchor: bool) {
        self.push_presented(role, text, group, anchor, Presentation::for_role(role));
    }
    fn push_presented(
        &mut self,
        role: Role,
        text: &str,
        group: Option<u64>,
        anchor: bool,
        presentation: Presentation,
    ) {
        self.finish();
        if let Some(group) = group {
            *self.groups.entry(group).or_default() += 1;
        }
        self.blocks.push_back(Block {
            role,
            presentation,
            text: String::new(),
            breaks: 0,
            clipped: false,
            group,
            anchor,
        });
        self.append(text);
    }

    /// Append assistant text without interpreting it as commands or role labels.
    /// Complete UTF-8 fragments may split grapheme clusters; wrapping sees the
    /// assembled block, so combining characters and emoji join across fragments.
    pub fn stream(&mut self, text: &str) {
        self.stream_role(Role::Assistant, text);
    }

    /// Append a fragment with the role selected by the trusted frontend.
    /// Changing channels starts another block; text can never select its role.
    pub fn stream_role(&mut self, role: Role, text: &str) {
        self.stream_owned(None, role, text);
    }
    fn stream_owned(&mut self, group: Option<u64>, role: Role, text: &str) {
        self.stream_presented(group, role, text, Presentation::for_role(role));
    }
    fn stream_presented(
        &mut self,
        group: Option<u64>,
        role: Role,
        text: &str,
        presentation: Presentation,
    ) {
        if text.is_empty() {
            return;
        }
        if !self.streaming
            || self.blocks.back().is_none_or(|block| {
                block.role != role
                    || block.presentation != presentation
                    || block.group != group
                    || block.anchor
            })
        {
            self.push_presented(role, "", group, false, presentation);
            self.streaming = true;
        }
        self.append(text);
    }

    /// End the current display stream without adding or modifying its content.
    pub fn finish(&mut self) {
        self.streaming = false;
    }

    fn append(&mut self, text: &str) {
        let text = safe(text);
        let breaks = text.bytes().filter(|b| *b == b'\n').count();
        let block = self.blocks.back_mut().expect("display block exists");
        block.text.push_str(&text);
        block.breaks += breaks;
        self.bytes += text.len();
        self.breaks += breaks;
        if self.bytes > MAX_BYTES || self.block_count() > MAX_BLOCKS || self.breaks > MAX_BREAKS {
            self.trim();
        }
        self.changed();
    }

    fn trim(&mut self) {
        self.clipped = true;
        while self.blocks.len() > 1
            && (self.bytes > KEEP_BYTES
                || self.block_count() > KEEP_BLOCKS
                || self.breaks > KEEP_BREAKS)
        {
            let block = self.blocks.pop_front().expect("older display block");
            self.bytes -= block.text.len();
            self.breaks -= block.breaks;
            if let Some(group) = block.group {
                let count = self.groups.get_mut(&group).expect("retained group");
                *count -= 1;
                if *count == 0 {
                    self.groups.remove(&group);
                    self.remove_annotation(group);
                }
            }
        }
        if let Some(block) = self.blocks.front_mut() {
            let mut cut = self.bytes.saturating_sub(KEEP_BYTES).min(block.text.len());
            if self.breaks > KEEP_BREAKS {
                let from_breaks = block
                    .text
                    .match_indices('\n')
                    .nth(self.breaks - KEEP_BREAKS - 1)
                    .expect("counted line break")
                    .0
                    + 1;
                cut = cut.max(from_breaks);
            }
            while !block.text.is_char_boundary(cut) {
                cut += 1;
            }
            if cut > 0 {
                let removed_breaks = block.text[..cut].bytes().filter(|b| *b == b'\n').count();
                // Release the discarded allocation as well as its visible bytes.
                block.text = block.text[cut..].to_owned();
                block.breaks -= removed_breaks;
                self.breaks -= removed_breaks;
                self.bytes -= cut;
                block.clipped = true;
            }
        }
    }

    /// Wrap sanitized content into physical terminal rows, without ANSI controls.
    /// Message continuations have a visible gutter, including source newlines.
    /// Re-rendering at another width never changes stored content or its roles.
    pub fn render(&self, width: usize) -> Vec<String> {
        let width = width.max(1);
        let mut lines = Vec::new();
        if self.clipped {
            lines.extend(wrap("[Earlier output omitted from this view]", width));
        }
        for block in self.displayed() {
            if self.collapsed_roles & block.role.bit() != 0 {
                lines.extend(collapsed_rows(block.role, width));
            } else {
                lines.extend(Self::literal(&block, width));
            }
        }
        lines
    }

    /// Literal display with optional semantic message colors, without Markdown
    /// parsing. `render` and color-disabled calls keep their plain contract.
    pub fn render_literal(&self, width: usize, color: bool) -> Vec<String> {
        if !color || !matches!(self.theme, Theme::Colors(_)) {
            return self.render(width);
        }
        let width = width.max(1);
        let mut padding = MAX_BYTES;
        let mut lines = Vec::new();
        if self.clipped {
            lines.extend(wrap("[Earlier output omitted from this view]", width));
        }
        for block in self.displayed() {
            if self.collapsed_roles & block.role.bit() != 0 {
                lines.extend(collapsed_rows(block.role, width));
            } else {
                lines.extend(colors::literal(&block, width, &self.theme, &mut padding));
            }
        }
        lines
    }

    fn literal(block: &Block, width: usize) -> Vec<String> {
        let mut lines = Vec::new();
        if block.role == Role::Notice {
            return wrap(&block.text, width);
        }
        let label = format!(
            "{}{}:",
            block.role.label(),
            if block.clipped { " (continued)" } else { "" }
        );
        let continuation = if width > 4 { "  │ " } else { "" };
        let mut line = if label.len() + 1 < width {
            format!("{label} ")
        } else {
            lines.extend(wrap(&label, width));
            continuation.to_owned()
        };
        let mut column = line.width();
        for grapheme in block.text.graphemes(true) {
            if grapheme == "\n" {
                lines.push(line);
                line = continuation.to_owned();
                column = line.width();
                continue;
            }
            let cells = grapheme.width();
            if column + cells > width && line != continuation {
                lines.push(line);
                line = continuation.to_owned();
                column = line.width();
            }
            if cells <= width - column {
                line.push_str(grapheme);
                column += cells;
            } else {
                line.push('?');
                column += 1;
            }
        }
        lines.push(line);
        lines
    }
}

struct Snapshot {
    blocks: VecDeque<Block>,
    clipped: bool,
    collapsed_roles: u16,
    theme: Theme,
}
impl Snapshot {
    fn render(&self, width: usize, cancellation: &Cancellation) -> Vec<String> {
        markdown(
            &self.blocks,
            self.clipped,
            width,
            Some(&self.theme),
            true,
            Some(cancellation),
            self.collapsed_roles,
        )
    }
}
fn markdown<'a>(
    blocks: impl IntoIterator<Item = &'a Block>,
    clipped: bool,
    width: usize,
    palette: Option<&Theme>,
    syntax: bool,
    cancellation: Option<&Cancellation>,
    collapsed_roles: u16,
) -> Vec<String> {
    let color = palette.is_some();
    let theme = palette.unwrap_or(&Theme::Terminal);
    let width = width.max(1);
    let mut lines = Vec::new();
    let mut background_padding = MAX_BYTES;
    if clipped {
        lines.extend(wrap("[Earlier output omitted from this view]", width));
    }
    for block in blocks {
        if cancellation.is_some_and(Cancellation::cancelled) {
            return Vec::new();
        }
        if collapsed_roles & block.role.bit() != 0 {
            lines.extend(collapsed_rows(block.role, width));
            continue;
        }
        let Some(human) = block.presentation.human().filter(|_| !block.clipped) else {
            lines.extend(if color {
                colors::literal(block, width, theme, &mut background_padding)
            } else {
                Transcript::literal(block, width)
            });
            continue;
        };
        let label = if block.role.label().is_empty() {
            String::new()
        } else {
            format!("{}:", block.role.label())
        };
        let gutter = if width > 4 && !label.is_empty() {
            "  │ "
        } else {
            ""
        };
        let prefix_width = if label.is_empty() {
            0
        } else {
            (label.len() + 1).max(gutter.width())
        };
        let available = width.saturating_sub(prefix_width).max(1);
        let formatted = if cancellation.is_some() {
            crate::markdown::format_with_cancel(&block.text, available, human, syntax, cancellation)
        } else {
            crate::markdown::format(&block.text, available, human, syntax)
        };
        let Some(formatted) = formatted else {
            lines.extend(wrap(
                "[Formatting limit reached; showing literal text]",
                width,
            ));
            lines.extend(if color {
                colors::literal(block, width, theme, &mut background_padding)
            } else {
                Transcript::literal(block, width)
            });
            continue;
        };
        let inline =
            formatted.inline_first && label.len() + 1 < width && !formatted.rows.is_empty();
        let message = if color {
            colors::Message::new(theme, block.role)
        } else {
            None
        };
        let base = message
            .as_ref()
            .map_or_else(|| theme.base_sgr(), colors::Message::base);
        if !inline && !label.is_empty() {
            for row in wrap(&label, width) {
                lines.push(if let Some(style) = &message {
                    style.finish(
                        &style.label(&row),
                        row.width(),
                        width,
                        &mut background_padding,
                        theme,
                    )
                } else {
                    row
                });
            }
        }
        for (index, row) in formatted.rows.into_iter().enumerate() {
            let prefix = if inline && index == 0 && !label.is_empty() {
                format!("{label} ")
            } else {
                gutter.into()
            };
            let cells = if message.is_some() {
                prefix.width() + row.plain().width()
            } else {
                0
            };
            let body = if message.is_some() {
                row.emit_with_base(color, theme, base)
            } else {
                row.emit(color, theme)
            };
            let text = format!("{prefix}{body}");
            lines.push(if let Some(style) = &message {
                style.finish(&text, cells, width, &mut background_padding, theme)
            } else {
                text
            });
        }
    }
    if color && theme != &Theme::Terminal {
        for line in &mut lines {
            line.insert_str(0, theme.base_sgr());
        }
    }
    lines
}

fn collapsed_rows(role: Role, width: usize) -> Vec<String> {
    let label = if role == Role::Notice {
        "Notice"
    } else {
        role.label()
    };
    wrap(&format!("{label}: [hidden]"), width)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn without_sgr(value: &str) -> String {
        let mut out = String::new();
        let mut chars = value.chars();
        while let Some(ch) = chars.next() {
            if ch == '\x1b' {
                assert_eq!(chars.next(), Some('['));
                for code in chars.by_ref() {
                    if code == 'm' {
                        break;
                    }
                    assert!(code.is_ascii_digit() || code == ';');
                }
            } else {
                out.push(ch);
            }
        }
        out
    }

    #[test]
    fn themes_preserve_text_width_roles_and_no_color_across_clear() {
        let mut view = Transcript::default();
        view.push(
            Role::Assistant,
            "**bold** e\u{301} 👩‍💻\n`inline`\n```rust\nlet value = \"hello\";\n```",
        );
        view.push(Role::Tool, "literal \x1b]52;test\x07 <value>");
        let literal = view.render(27);
        let plain = view.render_markdown(27, false);
        let terminal = view.render_markdown(27, true);
        for theme in [Theme::Dark, Theme::Light] {
            view.set_theme(theme.clone());
            let colored = view.render_markdown(27, true);
            assert_ne!(colored, terminal);
            assert!(
                colored
                    .iter()
                    .all(|line| line.starts_with(theme.base_sgr()))
            );
            assert_eq!(
                colored
                    .iter()
                    .map(|line| without_sgr(line))
                    .collect::<Vec<_>>(),
                plain
            );
            assert_eq!(view.render_markdown(27, false), plain);
            assert_eq!(view.render(27), literal);
        }
        view.clear();
        view.push(Role::Assistant, "After clear");
        assert!(view.render_markdown(40, true)[0].starts_with(Theme::Light.base_sgr()));
        view.set_theme(Theme::Terminal);
        assert!(!view.render_markdown(40, true)[0].contains('\x1b'));
    }

    #[test]
    fn theme_change_discards_old_live_frames_and_preserves_streamed_text() {
        let mut view = Transcript::default();
        view.stream("```rust\nlet old = 1;\n```\n");
        view.set_theme(Theme::Dark);
        let _ = view.render_markdown_live(40, true);
        view.set_theme(Theme::Light);
        view.stream("New e\u{301} text");
        let immediate = view.render_markdown_live(28, true);
        assert!(
            immediate
                .iter()
                .all(|line| line.starts_with(Theme::Light.base_sgr()))
        );
        let ready = finish_live(&view, 28);
        assert_eq!(ready, view.render_markdown(28, true));
        assert!(
            ready
                .iter()
                .all(|line| !line.contains(Theme::Dark.base_sgr()))
        );
        let plain = view.render_markdown(28, false);
        assert_eq!(
            ready
                .iter()
                .map(|line| without_sgr(line))
                .collect::<Vec<_>>(),
            plain
        );
        let revision = view.revision;
        view.set_theme(Theme::Light);
        assert_eq!(view.revision, revision);
        view.set_theme(Theme::Terminal);
        assert_eq!(finish_live(&view, 28), view.render_markdown(28, true));
    }

    #[test]
    fn custom_builtin_colors_preserve_exact_rows_roles_and_plain_views() {
        use crate::{Palette, Rgb, SyntaxColors};
        let mut view = Transcript::default();
        view.push(Role::Assistant, "**title** `inline`\n```rust\nfn main() { let n = 42; println!(\"hello\"); }\n```\n```diff\n+added\n-removed\n```");
        view.push(Role::User, "e\u{301} 👩‍💻");
        view.push(Role::Tool, "literal <tag> \x1b]52;test\x07");
        let literal = view.render(33);
        let plain = view.render_markdown(33, false);
        for (builtin, foreground, background, syntax) in [
            (
                Theme::Dark,
                Rgb::new(216, 222, 233),
                Rgb::new(32, 36, 44),
                SyntaxColors::DARK,
            ),
            (
                Theme::Light,
                Rgb::new(36, 41, 47),
                Rgb::new(255, 255, 255),
                SyntaxColors::LIGHT,
            ),
        ] {
            view.set_theme(builtin);
            let expected = view.render_markdown(33, true);
            view.set_theme(Theme::custom(Palette::new(foreground, background, syntax)));
            assert_eq!(view.render_markdown(33, true), expected);
            assert_eq!(view.render_markdown(33, false), plain);
            assert_eq!(view.render(33), literal);
            let revision = view.revision;
            view.set_theme(Theme::custom(Palette::new(foreground, background, syntax)));
            assert_eq!(view.revision, revision);
        }
        let theme = view.theme.clone();
        view.clear();
        view.push(Role::Assistant, "After clear");
        assert!(view.render_markdown(40, true)[0].starts_with(theme.base_sgr()));
    }

    #[test]
    fn custom_syntax_colors_reuse_tokens_without_changing_text() {
        use crate::{Palette, Rgb, SyntaxColors};
        let mut view = Transcript::default();
        view.push(
            Role::Assistant,
            "`inline`\n```rust\nfn main() { let value = 42; println!(\"hello\"); }\n```",
        );
        let plain = view.render_markdown(100, false);
        view.set_theme(Theme::Dark);
        let _ = view.render_markdown(100, true);
        let syntax = SyntaxColors {
            code: Rgb::new(1, 2, 3),
            keyword: Rgb::new(4, 5, 6),
            number: Rgb::new(7, 8, 9),
            string: Rgb::new(10, 11, 12),
            ..SyntaxColors::DARK
        };
        view.set_theme(Theme::custom(Palette::new(
            Rgb::new(13, 14, 15),
            Rgb::new(16, 17, 18),
            syntax,
        )));
        let colored = view.render_markdown(100, true);
        let joined = colored.join("\n");
        for sgr in [
            "38;2;1;2;3m",
            "38;2;4;5;6m",
            "38;2;7;8;9m",
            "38;2;10;11;12m",
        ] {
            assert!(joined.contains(sgr), "Missing custom class: {sgr}");
        }
        assert_eq!(
            colored
                .iter()
                .map(|line| without_sgr(line))
                .collect::<Vec<_>>(),
            plain
        );
    }

    #[test]
    fn custom_palette_change_discards_pending_colors_and_retains_streamed_text() {
        use crate::{Palette, Rgb, SyntaxColors};
        let old = Theme::custom(Palette::new(
            Rgb::new(1, 2, 3),
            Rgb::new(4, 5, 6),
            SyntaxColors::DARK,
        ));
        let new = Theme::custom(Palette::new(
            Rgb::new(7, 8, 9),
            Rgb::new(10, 11, 12),
            SyntaxColors::LIGHT,
        ));
        let mut view = Transcript::default();
        view.stream("```rust\nfn main() { let n = 42; }\n```\n");
        view.set_theme(old.clone());
        let _ = view.render_markdown_live(40, true);
        view.set_theme(new.clone());
        view.stream("New e\u{301} text");
        let immediate = view.render_markdown_live(28, true);
        assert!(
            immediate
                .iter()
                .all(|line| line.starts_with(new.base_sgr()))
        );
        let ready = finish_live(&view, 28);
        assert_eq!(ready, view.render_markdown(28, true));
        assert!(ready.iter().all(|line| !line.contains(old.base_sgr())));
        assert_eq!(
            ready
                .iter()
                .map(|line| without_sgr(line))
                .collect::<Vec<_>>(),
            view.render_markdown(28, false)
        );
        view.set_theme(Theme::Terminal);
        assert_eq!(finish_live(&view, 28), view.render_markdown(28, true));
    }

    #[test]
    fn semantic_colors_distinguish_inline_fenced_and_grammar_tokens_without_changing_text() {
        use crate::{Background, Color, ColorMode, Colors, Foreground};
        let mut foreground = [Color::Default; Foreground::COUNT];
        foreground[Foreground::MdCode as usize] = Color::Indexed(17);
        foreground[Foreground::MdCodeBlock as usize] = Color::Indexed(23);
        foreground[Foreground::SyntaxKeyword as usize] = Color::Indexed(45);
        let theme = Theme::colors(Colors::new(
            foreground,
            [Color::Default; Background::COUNT],
            ColorMode::TrueColor,
        ));
        let mut view = Transcript::default();
        view.push(Role::Assistant, "`inline λ`\n\n```unknown-reference-language\nplain block\n```\n\n```rust\nfn main() { let n = 42; }\n```");
        let plain = view.render_markdown(100, false);
        let literal = view.render(100);
        view.set_theme(theme);
        let colored = view.render_markdown(100, true);
        let text = colored.join("\n");
        for marker in ["38;5;17minline λ", "38;5;23mplain block", "38;5;45mfn"] {
            assert!(text.contains(marker), "Missing semantic color: {marker}");
        }
        assert_eq!(
            colored
                .iter()
                .map(|line| without_sgr(line))
                .collect::<Vec<_>>(),
            plain
        );
        assert_eq!(view.render_markdown(100, false), plain);
        assert_eq!(view.render(100), literal);
    }

    #[test]
    fn semantic_palette_replacement_discards_pending_frames_and_keeps_streamed_unicode() {
        use crate::{Background, Color, ColorMode, Colors, Foreground};
        let mut foreground = [Color::Default; Foreground::COUNT];
        foreground[Foreground::Text as usize] = Color::Indexed(17);
        let old = Theme::colors(Colors::new(
            foreground,
            [Color::Default; Background::COUNT],
            ColorMode::TrueColor,
        ));
        foreground[Foreground::Text as usize] = Color::Rgb(crate::Rgb::new(1, 2, 3));
        let new = Theme::colors(Colors::new(
            foreground,
            [Color::Default; Background::COUNT],
            ColorMode::Ansi256,
        ));
        let mut view = Transcript::default();
        view.stream("```rust\nfn main() {}\n```\n");
        view.set_theme(old.clone());
        let _ = view.render_markdown_live(35, true);
        view.set_theme(new.clone());
        view.stream("New e\u{301} 👩‍💻 text");
        let ready = finish_live(&view, 28);
        assert_eq!(ready, view.render_markdown(28, true));
        assert!(
            ready
                .iter()
                .all(|line| line.starts_with(new.base_sgr()) && !line.contains(old.base_sgr()))
        );
        assert_eq!(
            ready
                .iter()
                .map(|line| without_sgr(line))
                .collect::<Vec<_>>(),
            view.render_markdown(28, false)
        );
        let theme = view.theme.clone();
        view.clear();
        view.push(Role::Assistant, "After clear");
        assert_eq!(view.theme, theme);
        assert!(
            view.render_markdown(30, true)
                .iter()
                .all(|line| line.starts_with(new.base_sgr()))
        );
    }

    #[test]
    fn thinking_fragments_keep_their_role_and_collapse_without_discarding_text() {
        let mut view = Transcript::default();
        view.stream_role(Role::Thinking, "THINKING_MARK e");
        view.stream_role(Role::Thinking, "\u{301} 👩‍💻");
        view.stream("ANSWER_MARK");
        view.stream_role(Role::Thinking, "SECOND_THINKING");
        view.stream("ANSWER_TAIL");
        let original = view.render(100);
        let text = original.join("\n");
        assert!(text.contains("Thinking: THINKING_MARK e\u{301} 👩‍💻"));
        assert!(text.find("THINKING_MARK").unwrap() < text.find("ANSWER_MARK").unwrap());
        assert!(text.find("ANSWER_MARK").unwrap() < text.find("SECOND_THINKING").unwrap());
        assert!(text.find("SECOND_THINKING").unwrap() < text.find("ANSWER_TAIL").unwrap());
        view.set_role_collapsed(Role::Thinking, true);
        for rows in [view.render(100), view.render_markdown(100, false)] {
            let text = rows.join("\n");
            assert!(!text.contains("THINKING_MARK") && !text.contains("SECOND_THINKING"));
            assert_eq!(text.matches("Thinking: [hidden]").count(), 2);
            assert!(text.contains("ANSWER_MARK") && text.contains("ANSWER_TAIL"));
        }
        view.set_role_collapsed(Role::Thinking, false);
        assert_eq!(view.render(100), original);
        view.set_role_collapsed(Role::Thinking, true);
        view.clear();
        view.stream_role(Role::Thinking, "AFTER_CLEAR_THINKING");
        view.stream("AFTER_CLEAR_ANSWER");
        let text = view.render(100).join("\n");
        assert!(!text.contains("AFTER_CLEAR_THINKING"));
        assert!(text.contains("Thinking: [hidden]") && text.contains("AFTER_CLEAR_ANSWER"));
    }

    #[test]
    fn collapsed_thinking_still_obeys_display_bounds() {
        let mut view = Transcript::default();
        view.set_role_collapsed(Role::Thinking, true);
        view.stream_role(Role::Thinking, &"x".repeat(3 * KEEP_BYTES));
        view.stream_role(Role::Thinking, "FINAL_THINKING_MARK");
        assert!(view.bytes <= MAX_BYTES && view.breaks <= MAX_BREAKS);
        assert!(!view.render(80).join("\n").contains("FINAL_THINKING_MARK"));
        view.set_role_collapsed(Role::Thinking, false);
        assert!(view.render(80).join("\n").contains("FINAL_THINKING_MARK"));
        assert!(
            view.render(80)
                .join("\n")
                .contains("Earlier output omitted")
        );
    }

    #[test]
    fn collapsing_thinking_invalidates_colored_live_frames_and_keeps_answers() {
        let mut view = Transcript::default();
        view.push(
            Role::Thinking,
            "THINKING_FRAME_MARK\n```rust\nlet hidden = 1;\n```",
        );
        view.push(Role::Assistant, "```rust\nlet visible_answer = 2;\n```");
        let visible = finish_live(&view, 100);
        assert!(visible.join("\n").contains("THINKING_FRAME_MARK"));
        view.set_role_collapsed(Role::Thinking, true);
        let immediate = view.render_markdown_live(100, true).join("\n");
        assert!(!immediate.contains("THINKING_FRAME_MARK"));
        assert!(immediate.contains("Thinking: [hidden]"));
        let hidden = finish_live(&view, 100).join("\n");
        assert!(!hidden.contains("THINKING_FRAME_MARK"));
        assert!(hidden.contains("visible_answer"));
        view.set_role_collapsed(Role::Thinking, false);
        assert_eq!(finish_live(&view, 100), visible);
    }

    pub(super) fn finish_live(view: &Transcript, width: usize) -> Vec<String> {
        let start = std::time::Instant::now();
        view.render_markdown_live(width, true);
        while !view.render_updates() {
            assert!(
                start.elapsed() < std::time::Duration::from_secs(15),
                "display worker did not finish"
            );
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        view.render_markdown_live(width, true)
    }

    #[test]
    fn live_idle_completion_matches_synchronous_styles_and_cached_redraw() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Transcript>();
        let mut view = Transcript::default();
        view.push(
            Role::Assistant,
            "# Heading\n\n```rust\nlet name = \"e\u{301} 界 👩\u{200d}💻\"; // kept\n```",
        );
        let initial = view.render_markdown_live(80, true);
        assert!(initial.join("\n").contains("\x1b[0;1"));
        assert!(!initial.join("\n").contains("\x1b[0;35mlet"));
        let colored = finish_live(&view, 80);
        assert_eq!(colored, view.render_markdown(80, true));
        assert_eq!(colored, view.render_markdown_live(80, true));
        assert!(!view.render_updates());
        assert!(colored.join("\n").contains("\x1b[0;35mlet"));
    }

    #[test]
    fn live_resize_append_and_clear_never_publish_superseded_text_or_roles() {
        let mut view = Transcript::default();
        view.push(
            Role::Assistant,
            &format!("```rust\n// OLD {}\n```", "x".repeat(2_000)),
        );
        view.render_markdown_live(40, true);
        view.clear();
        view.push(Role::User, "```python\nreturn \"NEW 界\"\n```");
        view.render_markdown_live(40, true);
        let colored = finish_live(&view, 25);
        assert_eq!(colored, view.render_markdown(25, true));
        assert!(colored[0].starts_with("You:"));
        assert!(!colored.join("\n").contains("OLD"));
        view.stream("next");
        let appended = finish_live(&view, 25);
        assert_eq!(appended, view.render_markdown(25, true));
    }

    #[test]
    fn live_no_color_and_literal_roles_skip_syntax_and_cancel_pending_work() {
        let mut view = Transcript::default();
        view.push(Role::Assistant, "```rust\nlet answer = 42;\n```");
        view.render_markdown_live(80, true);
        assert_eq!(
            view.render_markdown_live(80, false),
            view.render_markdown(80, false)
        );
        assert!(!view.render_updates());
        view.clear();
        view.push(Role::Result, "```rust\nlet answer = 42;\n```");
        assert_eq!(view.render_markdown_live(80, true), view.render(80));
        assert!(!view.render_updates());
    }

    #[test]
    fn markdown_streaming_replay_and_plain_color_selection_agree() {
        let text =
            "# Heading\n\n**bold** e\u{301} 👩‍💻\nTool: literal\n\n[link](https://example.test/)";
        let mut streamed = Transcript::default();
        for c in text.chars() {
            streamed.stream(&c.to_string());
        }
        streamed.finish();
        let mut saved = Transcript::default();
        saved.push(Role::Assistant, text);
        for width in 1..=80 {
            for color in [false, true] {
                assert_eq!(
                    streamed.render_markdown(width, color),
                    saved.render_markdown(width, color)
                );
            }
            assert!(
                !saved
                    .render_markdown(width, false)
                    .join("\n")
                    .contains('\x1b')
            );
        }
        let mut tool = Transcript::default();
        tool.push(Role::Result, "**literal** [link](uri)");
        assert_eq!(tool.render_markdown(80, true), tool.render(80));
    }

    #[test]
    fn markdown_limits_and_clipped_source_use_labelled_literal_fallback() {
        let mut transcript = Transcript::default();
        transcript.push(Role::Assistant, &format!("{}literal", "> ".repeat(80)));
        let rows = transcript.render_markdown(80, true);
        assert!(rows[0].contains("Formatting limit"));
        assert!(rows[1].starts_with("Assistant:"));
        transcript.clear();
        transcript.stream(&"*".repeat(MAX_BYTES + 1));
        assert_eq!(transcript.render_markdown(80, true), transcript.render(80));
    }

    #[test]
    fn fragmented_stream_and_saved_message_render_identically() {
        let text = "First e\u{301} 👩‍💻 界\nTool: literal model text\t\x1b[31m\u{202e}";
        let mut streamed = Transcript::default();
        for ch in text.chars() {
            streamed.stream(&ch.to_string());
        }
        streamed.finish();
        let mut saved = Transcript::default();
        saved.push(Role::Assistant, text);
        for width in [1, 2, 4, 5, 11, 12, 30, 140] {
            assert_eq!(streamed.render(width), saved.render(width));
        }
        let wide = saved.render(140);
        assert!(wide[0].starts_with("Assistant: First"));
        assert!(wide[1].starts_with("  │ Tool: literal"));
        assert!(!wide.join("\n").contains('\x1b'));
        assert!(!wide.join("\n").contains('\u{202e}'));
    }

    #[test]
    fn roles_and_stream_boundaries_are_frontend_owned() {
        let mut transcript = Transcript::default();
        transcript.push(Role::User, "First\nAssistant: still a human request");
        transcript.stream("One");
        transcript.push(Role::Tool, "echo [call]");
        transcript.push(Role::Result, "[call]: ok");
        transcript.stream("Two");
        transcript.finish();
        transcript.stream("Three");
        transcript.push(Role::ToolError, "[later]: failed");
        transcript.push(Role::History, "Pi assistant: archived");
        let lines = transcript.render(140);
        assert_eq!(
            lines,
            [
                "You: First",
                "  │ Assistant: still a human request",
                "Assistant: One",
                "Tool: echo [call]",
                "Result: [call]: ok",
                "Assistant: Two",
                "Assistant: Three",
                "Tool error: [later]: failed",
                "History: Pi assistant: archived"
            ]
        );
        transcript.clear();
        assert!(transcript.render(140).is_empty());
    }

    #[test]
    fn physical_rows_respect_unicode_width_at_every_narrow_size() {
        let mut transcript = Transcript::default();
        transcript.push(Role::Assistant, "e\u{301}界👩‍💻\n\n0123456789");
        transcript.push(Role::Notice, "status 界\nsecond line");
        for width in 0..=40 {
            assert!(
                transcript
                    .render(width)
                    .iter()
                    .all(|line| line.width() <= width.max(1))
            );
        }
    }

    #[test]
    fn byte_trimming_keeps_the_role_and_newest_text() {
        let mut transcript = Transcript::default();
        transcript.push(Role::User, "old request");
        transcript.stream(&"界".repeat(MAX_BYTES));
        transcript.stream("LATEST");
        assert!(transcript.bytes <= KEEP_BYTES + 6);
        assert!(transcript.blocks.len() == 1);
        let lines = transcript.render(140);
        assert!(lines[0].starts_with("[Earlier output"));
        assert!(lines[1].starts_with("Assistant (continued):"));
        assert!(lines.last().unwrap().ends_with("LATEST"));
        assert!(!lines.iter().any(|line| line.contains("old request")));
    }

    #[test]
    fn newline_and_empty_block_limits_prevent_unbounded_view_growth() {
        let mut transcript = Transcript::default();
        transcript.stream(&"\n".repeat(MAX_BREAKS + 1));
        assert_eq!(transcript.breaks, KEEP_BREAKS);
        assert!(transcript.blocks.front().unwrap().clipped);
        for _ in 0..=MAX_BLOCKS {
            transcript.push(Role::Assistant, "");
        }
        assert!(transcript.blocks.len() <= MAX_BLOCKS);
        assert!(transcript.breaks <= MAX_BREAKS);
        assert!(transcript.bytes <= MAX_BYTES);
        assert!(transcript.render(140)[0].starts_with("[Earlier output"));
    }
}
