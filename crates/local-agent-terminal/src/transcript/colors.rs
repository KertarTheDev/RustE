//! Semantic message colors from trusted roles; no role inference from text.
use super::*;
use crate::{Background, Color, Colors, Foreground};

pub(super) struct Message<'a> {
    colors: &'a Colors,
    base: String,
    label: Foreground,
    background: Option<Background>,
}
impl<'a> Message<'a> {
    pub(super) fn new(theme: &'a Theme, role: Role) -> Option<Self> {
        let Theme::Colors(colors) = theme else {
            return None;
        };
        let (text, label, background) = match role {
            Role::User => (
                Foreground::UserMessageText,
                Foreground::UserMessageText,
                Some(Background::UserMessageBg),
            ),
            Role::Assistant => (Foreground::Text, Foreground::Text, None),
            Role::Thinking => (Foreground::ThinkingText, Foreground::ThinkingText, None),
            Role::Tool => (
                Foreground::ToolOutput,
                Foreground::ToolTitle,
                Some(Background::ToolPendingBg),
            ),
            Role::Result => (
                Foreground::ToolOutput,
                Foreground::ToolTitle,
                Some(Background::ToolSuccessBg),
            ),
            Role::ToolError => (
                Foreground::ToolOutput,
                Foreground::ToolTitle,
                Some(Background::ToolErrorBg),
            ),
            Role::History => (Foreground::Dim, Foreground::Muted, None),
            Role::Notice => (
                Foreground::CustomMessageText,
                Foreground::CustomMessageLabel,
                Some(Background::CustomMessageBg),
            ),
            Role::Diagnostic => (Foreground::Warning, Foreground::Warning, None),
        };
        let base = format!(
            "\x1b[0m{}{}",
            colors.foreground_sgr(text),
            background
                .map(|slot| colors.background_sgr(slot))
                .unwrap_or("\x1b[49m")
        );
        Some(Self {
            colors,
            base,
            label,
            background,
        })
    }
    pub(super) fn base(&self) -> &str {
        &self.base
    }
    pub(super) fn label(&self, label: &str) -> String {
        format!(
            "{}{label}{}",
            self.colors.foreground_sgr(self.label),
            self.base
        )
    }
    pub(super) fn finish(
        &self,
        text: &str,
        cells: usize,
        width: usize,
        budget: &mut usize,
        theme: &Theme,
    ) -> String {
        // Bound extra canvas padding across the whole render, including callers
        // supplying nonphysical geometry. This never edits retained text.
        let padding = if self
            .background
            .is_some_and(|slot| self.colors.background(slot) != Color::Default)
        {
            width.saturating_sub(cells).min(*budget)
        } else {
            0
        };
        *budget -= padding;
        format!(
            "{}{text}{}{}",
            self.base,
            " ".repeat(padding),
            theme.base_sgr()
        )
    }
}

pub(super) fn literal(
    block: &Block,
    width: usize,
    theme: &Theme,
    padding: &mut usize,
) -> Vec<String> {
    let rows = Transcript::literal(block, width);
    let Some(style) = Message::new(theme, block.role) else {
        return rows;
    };
    let label = format!("{}:", block.role.label());
    rows.into_iter()
        .enumerate()
        .map(|(index, row)| {
            let cells = row.width();
            let text = if index == 0 && !block.role.label().is_empty() && row.starts_with(&label) {
                format!("{}{}", style.label(&label), &row[label.len()..])
            } else {
                row
            };
            style.finish(&text, cells, width, padding, theme)
        })
        .collect()
}

#[cfg(test)]
mod tests;
