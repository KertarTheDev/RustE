//! Frontend-owned display groups and replaceable annotations; never journal data.
use super::*;

impl Transcript {
    /// Add a zero-width anchor for an otherwise empty frontend-owned group.
    pub fn anchor_group(&mut self, group: u64) {
        if !self.has_group(group) {
            self.push_block(Role::Notice, "", Some(group), true);
        }
    }
    /// Append one block belonging to a frontend-selected source group.
    pub fn push_group(&mut self, group: u64, role: Role, text: &str) {
        self.push_block(role, text, Some(group), false);
    }
    /// Stream a channel within a frontend group. Unowned input stays separate.
    pub fn stream_group(&mut self, group: u64, role: Role, text: &str) {
        self.stream_owned(Some(group), role, text);
    }
    pub fn has_group(&self, group: u64) -> bool {
        self.groups.contains_key(&group)
    }
    /// Attach literal display text after a group's last retained block. A missing
    /// group is ignored. Annotations share the transcript's byte/block/line bounds;
    /// an individual annotation retains at most its newest 8 KiB of sanitized text.
    pub fn set_annotation(&mut self, group: u64, role: Role, text: &str) -> bool {
        if !self.has_group(group) {
            return false;
        }
        let mut text = safe(text);
        let clipped = text.len() > 8192;
        if clipped {
            let mut cut = text.len() - 8192;
            while !text.is_char_boundary(cut) {
                cut += 1;
            }
            text = text[cut..].to_owned();
        }
        if self
            .annotations
            .get(&group)
            .is_some_and(|old| old.text == text && old.role == role && old.clipped == clipped)
        {
            return true;
        }
        self.remove_annotation(group);
        if !text.is_empty() {
            let breaks = text.bytes().filter(|b| *b == b'\n').count();
            self.bytes += text.len();
            self.breaks += breaks;
            self.annotations.insert(
                group,
                Block {
                    role,
                    presentation: Presentation::Literal,
                    text,
                    breaks,
                    clipped,
                    group: Some(group),
                    anchor: false,
                },
            );
            if self.bytes > MAX_BYTES || self.block_count() > MAX_BLOCKS || self.breaks > MAX_BREAKS
            {
                self.trim();
            }
        }
        self.changed();
        self.has_group(group)
    }
    /// Remove only attached annotations for a role, leaving original blocks.
    pub fn clear_annotations(&mut self, role: Role) {
        let keys = self
            .annotations
            .iter()
            .filter_map(|(group, b)| (b.role == role).then_some(*group))
            .collect::<Vec<_>>();
        if !keys.is_empty() {
            for group in keys {
                self.remove_annotation(group);
            }
            self.changed();
        }
    }
    /// Hide a role without a placeholder, keeping its bounded display data.
    /// This policy survives clear and invalidates pending colored frames.
    pub fn set_role_hidden(&mut self, role: Role, hidden: bool) {
        let next = if hidden {
            self.hidden_roles | role.bit()
        } else {
            self.hidden_roles & !role.bit()
        };
        if next != self.hidden_roles {
            self.hidden_roles = next;
            self.changed();
        }
    }
    pub(super) fn block_count(&self) -> usize {
        self.blocks.len() + self.annotations.len()
    }
    pub(super) fn remove_annotation(&mut self, group: u64) {
        if let Some(old) = self.annotations.remove(&group) {
            self.bytes -= old.text.len();
            self.breaks -= old.breaks;
        }
    }
    pub(super) fn displayed(&self) -> Vec<std::borrow::Cow<'_, Block>> {
        let mut last = BTreeMap::new();
        if !self.annotations.is_empty() {
            for (index, block) in self.blocks.iter().enumerate() {
                if let Some(group) = block.group {
                    last.insert(group, index);
                }
            }
        }
        let mut result = Vec::new();
        for (index, block) in self.blocks.iter().enumerate() {
            if !block.anchor && self.hidden_roles & block.role.bit() == 0 {
                result.push(self.preview(block));
            }
            if let Some(group) = block.group
                && last.get(&group) == Some(&index)
                && let Some(annotation) = self.annotations.get(&group)
                && self.hidden_roles & annotation.role.bit() == 0
            {
                result.push(self.preview(annotation));
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn annotation_changes_and_visibility_invalidate_pending_colored_frames() {
        let mut t = Transcript::default();
        t.push_group(1, Role::Assistant, "```rust\nlet answer = 7;\n```");
        t.set_annotation(1, Role::Diagnostic, "old annotation");
        let shown = super::super::tests::finish_live(&t, 100);
        assert!(shown.join("\n").contains("old annotation"));
        t.set_annotation(1, Role::Diagnostic, "new annotation");
        t.render_markdown_live(100, true);
        t.set_role_hidden(Role::Diagnostic, true);
        let hidden = super::super::tests::finish_live(&t, 100).join("\n");
        assert!(!hidden.contains("annotation"));
        assert!(hidden.contains("answer"));
        t.set_role_hidden(Role::Diagnostic, false);
        let shown = super::super::tests::finish_live(&t, 100).join("\n");
        assert!(shown.contains("new annotation") && !shown.contains("old annotation"));
    }
    #[test]
    fn annotations_follow_owned_fragments_without_owning_queued_input() {
        let mut t = Transcript::default();
        t.anchor_group(7);
        t.stream_group(7, Role::Thinking, "earlier reasoning");
        t.push(Role::User, "queued human input");
        t.stream_group(7, Role::Assistant, "answer");
        t.push(Role::Tool, "next tool");
        assert!(t.set_annotation(7, Role::Diagnostic, "saved usage"));
        assert_eq!(
            t.render(80),
            vec![
                "Thinking: earlier reasoning",
                "You: queued human input",
                "Assistant: answer",
                "Diagnostic: saved usage",
                "Tool: next tool"
            ]
        );
        assert!(t.set_annotation(7, Role::Diagnostic, "replacement"));
        let rows = t.render(80).join("\n");
        assert!(!rows.contains("saved usage"));
        assert!(rows.contains("replacement"));
        assert!(!t.set_annotation(99, Role::Diagnostic, "unowned"));
        t.set_role_hidden(Role::Diagnostic, true);
        for rows in [
            t.render(80),
            t.render_markdown(80, false),
            t.render_markdown_live(80, true),
        ] {
            let rows = rows.join("\n");
            assert!(!rows.contains("replacement"));
            assert!(!rows.contains("[hidden]"));
            assert!(rows.contains("answer"));
        }
        t.set_role_hidden(Role::Diagnostic, false);
        assert!(t.render(80).join("\n").contains("replacement"));
        t.clear_annotations(Role::Diagnostic);
        assert!(!t.render(80).join("\n").contains("replacement"));
    }
    #[test]
    fn empty_group_anchors_show_only_their_annotation_and_clear_preserves_visibility() {
        let mut t = Transcript::default();
        t.anchor_group(1);
        assert!(t.render(80).is_empty());
        t.set_annotation(1, Role::Diagnostic, "tool-only response usage");
        assert_eq!(t.render(80), vec!["Diagnostic: tool-only response usage"]);
        t.set_role_hidden(Role::Diagnostic, true);
        t.clear();
        assert!(!t.has_group(1));
        assert!(t.annotations.is_empty());
        t.anchor_group(2);
        t.set_annotation(2, Role::Diagnostic, "new session");
        assert!(t.render(80).is_empty());
        t.set_role_hidden(Role::Diagnostic, false);
        assert_eq!(t.render(80), vec!["Diagnostic: new session"]);
    }
    #[test]
    fn hidden_annotations_share_history_bounds_and_evicted_groups_release_their_data() {
        let mut t = Transcript::default();
        t.set_role_hidden(Role::Diagnostic, true);
        for group in 0..5000 {
            t.push_group(group, Role::Assistant, "retained reply");
            t.set_annotation(group, Role::Diagnostic, &"x\n".repeat(5000));
            assert!(
                t.bytes <= MAX_BYTES && t.breaks <= MAX_BREAKS && t.block_count() <= MAX_BLOCKS
            );
            assert!(t.annotations.keys().all(|key| t.has_group(*key)));
        }
        assert!(!t.has_group(0));
        assert!(!t.annotations.contains_key(&0));
        assert!(t.has_group(4999));
        assert!(t.annotations[&4999].text.len() <= 8192);
        t.clear_annotations(Role::Diagnostic);
        assert!(t.annotations.is_empty());
        assert_eq!(
            t.bytes,
            t.blocks.iter().map(|b| b.text.len()).sum::<usize>()
        );
        assert_eq!(t.breaks, t.blocks.iter().map(|b| b.breaks).sum::<usize>());
    }
}
