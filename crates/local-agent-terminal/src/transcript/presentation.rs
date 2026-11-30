//! Frontend-selected formatting, independent of a block's provenance role.
use super::*;

/// How to display a block in Markdown views. Its trusted role and retained text
/// are independent: formatting never makes a history block a current reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presentation {
    /// Keep markup literal, including in a Markdown view.
    Literal,
    /// Keep human source list markers and escaped punctuation.
    HumanMarkdown,
    /// Format assistant Markdown with the usual normalized list markers.
    AssistantMarkdown,
}

impl Presentation {
    pub(super) fn for_role(role: Role) -> Self {
        match role {
            Role::User => Self::HumanMarkdown,
            Role::Assistant | Role::Thinking => Self::AssistantMarkdown,
            _ => Self::Literal,
        }
    }

    pub(super) fn human(self) -> Option<bool> {
        match self {
            Self::Literal => None,
            Self::HumanMarkdown => Some(true),
            Self::AssistantMarkdown => Some(false),
        }
    }
}

impl Transcript {
    /// Add a complete block with frontend-selected formatting. Literal views
    /// still retain the sanitized source, and the role still supplies its label,
    /// colors and visibility. The text cannot choose any of those policies.
    ///
    /// ```
    /// use local_agent_terminal::transcript::{Presentation, Role, Transcript};
    /// let mut view = Transcript::default();
    /// view.push_with_presentation(Role::History, "**Saved answer**",
    ///     Presentation::AssistantMarkdown);
    /// assert_eq!(view.render_markdown(80, false), ["History: Saved answer"]);
    /// assert_eq!(view.render(80), ["History: **Saved answer**"]);
    /// ```
    pub fn push_with_presentation(&mut self, role: Role, text: &str, presentation: Presentation) {
        self.push_presented(role, text, None, false, presentation);
    }

    /// Add a formatted block to a frontend-owned group. Attached annotations
    /// remain literal and keep their existing retention and visibility rules.
    pub fn push_group_with_presentation(
        &mut self,
        group: u64,
        role: Role,
        text: &str,
        presentation: Presentation,
    ) {
        self.push_presented(role, text, Some(group), false, presentation);
    }

    /// Append a formatted fragment. A change of role, group or presentation
    /// starts a new block; complete UTF-8 fragments may split a grapheme.
    pub fn stream_with_presentation(&mut self, role: Role, text: &str, presentation: Presentation) {
        self.stream_presented(None, role, text, presentation);
    }

    /// Stream a formatted channel within a frontend-owned group.
    pub fn stream_group_with_presentation(
        &mut self,
        group: u64,
        role: Role,
        text: &str,
        presentation: Presentation,
    ) {
        self.stream_presented(Some(group), role, text, presentation);
    }
}

#[cfg(test)]
mod tests;
