//! Frontend-selected logical-line previews; retained text is never shortened.
use super::*;
use std::borrow::Cow;

impl Transcript {
    /// Limit a role's displayed source lines, before physical wrapping, with a
    /// marker counting omitted lines. `None` expands every retained line and
    /// `Some(0)` shows only the omission marker. Defaults leave all roles full.
    /// The policy survives `clear`; changing it invalidates pending frames.
    /// This never alters retained text, journal data or model context.
    ///
    /// ```
    /// use local_agent_terminal::transcript::{Role, Transcript};
    /// let mut view = Transcript::default();
    /// view.push(Role::Result, "first\nsecond");
    /// view.set_role_line_limit(Role::Result, Some(1));
    /// assert!(view.render(80).join("\n").contains("1 more lines"));
    /// view.set_role_line_limit(Role::Result, None);
    /// assert!(view.render(80).join("\n").contains("second"));
    /// ```
    pub fn set_role_line_limit(&mut self, role: Role, lines: Option<usize>) {
        let changed = match lines {
            Some(lines) => self.preview_lines.insert(role.bit(), lines) != Some(lines),
            None => self.preview_lines.remove(&role.bit()).is_some(),
        };
        if changed {
            self.changed();
        }
    }

    /// The frontend's current logical-line preview limit for a role.
    pub fn role_line_limit(&self, role: Role) -> Option<usize> {
        self.preview_lines.get(&role.bit()).copied()
    }

    pub(super) fn preview<'a>(&self, block: &'a Block) -> Cow<'a, Block> {
        let Some(limit) = self.role_line_limit(block.role) else {
            return Cow::Borrowed(block);
        };
        let total = block.breaks + 1;
        if limit >= total || self.collapsed_roles & block.role.bit() != 0 {
            return Cow::Borrowed(block);
        }
        let end = if limit == 0 {
            0
        } else {
            block
                .text
                .match_indices('\n')
                .nth(limit - 1)
                .map_or(block.text.len(), |(index, _)| index)
        };
        let marker = format!("... ({} more lines)", total - limit);
        let text = if limit == 0 {
            marker
        } else {
            format!("{}\n{marker}", &block.text[..end])
        };
        Cow::Owned(Block {
            role: block.role,
            presentation: block.presentation,
            text,
            breaks: limit,
            clipped: block.clipped,
            group: block.group,
            anchor: block.anchor,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    include!("../../tests/fixtures/tool-output-pi.rs");

    #[test]
    fn original_tool_fallback_vectors_preserve_shown_text_and_omitted_counts() {
        assert_eq!(PI_TOOL_OUTPUT_CASES.len(), 120);
        for &(source, expanded, shown, remaining) in PI_TOOL_OUTPUT_CASES {
            let expected = if remaining == 0 {
                shown.to_owned()
            } else {
                format!("{shown}\n... ({remaining} more lines)")
            };
            for role in [Role::Result, Role::ToolError] {
                let mut view = Transcript::default();
                view.push(role, source);
                view.set_role_line_limit(role, (!expanded).then_some(10));
                let rows = view.render(1_000_000);
                let (first, rest) = rows.split_first().unwrap();
                let actual =
                    std::iter::once(first.strip_prefix(&format!("{}: ", role.label())).unwrap())
                        .chain(rest.iter().map(|row| row.strip_prefix("  │ ").unwrap()))
                        .collect::<Vec<_>>()
                        .join("\n");
                assert_eq!(actual, expected, "expanded={expanded}, role={role:?}");
                view.set_role_line_limit(role, None);
                assert_eq!(view.blocks.front().unwrap().text, source);
            }
        }
    }

    #[test]
    fn preview_counts_logical_lines_and_expansion_restores_exact_source() {
        let mut t = Transcript::default();
        let source = "界界界 first\nsecond\nthird\n";
        t.push(Role::Result, source);
        let retained = t.blocks.front().unwrap().text.clone();
        let full = t.render(12);
        t.set_role_line_limit(Role::Result, Some(2));
        let shown = t.render(12).join("\n");
        assert!(shown.contains("second") && !shown.contains("third"));
        assert!(t.render(80).join("\n").contains("2 more lines"));
        assert_eq!(t.blocks.front().unwrap().text, retained);
        t.set_role_line_limit(Role::Result, None);
        assert_eq!(t.render(12), full);
        assert_eq!(t.blocks.front().unwrap().text, source);
    }

    #[test]
    fn empty_zero_unbounded_and_clear_keep_the_frontend_policy_explicit() {
        let mut t = Transcript::default();
        assert_eq!(t.role_line_limit(Role::Result), None);
        t.set_role_line_limit(Role::Result, Some(0));
        t.push(Role::Result, "one\ntwo");
        assert_eq!(t.render(80), ["Result: ... (2 more lines)"]);
        t.clear();
        assert_eq!(t.role_line_limit(Role::Result), Some(0));
        t.push(Role::Result, "");
        assert_eq!(t.render(80), ["Result: ... (1 more lines)"]);
        t.set_role_line_limit(Role::Result, Some(usize::MAX));
        assert_eq!(t.render(80), ["Result: "]);
    }

    #[test]
    fn preview_applies_to_annotations_without_hiding_other_roles_or_growing_history() {
        let mut t = Transcript::default();
        t.push_group(7, Role::Assistant, "visible answer");
        t.set_annotation(7, Role::Result, "one\ntwo\nthree");
        let (bytes, breaks) = (t.bytes, t.breaks);
        t.set_role_line_limit(Role::Result, Some(1));
        assert_eq!(
            t.render(80),
            [
                "Assistant: visible answer",
                "Result: one",
                "  │ ... (2 more lines)"
            ]
        );
        assert_eq!((t.bytes, t.breaks), (bytes, breaks));
        t.set_role_hidden(Role::Result, true);
        assert_eq!(t.render(80), ["Assistant: visible answer"]);
        t.set_role_hidden(Role::Result, false);
        t.set_role_collapsed(Role::Result, true);
        assert!(!t.render(80).join("\n").contains("one"));
        t.set_role_collapsed(Role::Result, false);
        t.set_role_line_limit(Role::Result, None);
        assert!(t.render(80).join("\n").contains("three"));
    }

    #[test]
    fn live_markdown_frames_cannot_restore_a_superseded_preview() {
        let mut t = Transcript::default();
        t.push(Role::Assistant, "```rust\nlet answer = 42;\n```");
        t.push(Role::Result, "first\nHIDDEN_RESULT_LINE");
        t.render_markdown_live(100, true);
        t.set_role_line_limit(Role::Result, Some(1));
        let shown = super::super::tests::finish_live(&t, 100).join("\n");
        assert!(shown.contains("first") && !shown.contains("HIDDEN_RESULT_LINE"));
        t.set_role_line_limit(Role::Result, None);
        let expanded = super::super::tests::finish_live(&t, 100).join("\n");
        assert!(expanded.contains("HIDDEN_RESULT_LINE"));
    }

    #[test]
    fn plain_colored_and_markdown_previews_agree_while_streams_keep_growing() {
        let mut t = Transcript::default();
        t.set_theme(Theme::colors(crate::Colors::new(
            std::array::from_fn(|_| crate::Color::Default),
            std::array::from_fn(|_| crate::Color::Default),
            crate::ColorMode::TrueColor,
        )));
        t.set_role_line_limit(Role::ToolError, Some(1));
        t.stream_role(Role::ToolError, "first\nsecond");
        for rows in [
            t.render(100),
            t.render_literal(100, true),
            t.render_markdown(100, true),
        ] {
            let rows = rows.join("\n");
            assert!(rows.contains("first") && rows.contains("1 more lines"));
            assert!(!rows.contains("second"));
        }
        t.stream_role(Role::ToolError, "\nthird");
        assert!(t.render(100).join("\n").contains("2 more lines"));
        t.set_role_line_limit(Role::ToolError, None);
        let full = t.render(100).join("\n");
        assert!(full.contains("first") && full.contains("second") && full.contains("third"));
    }
}
