use super::*;
use std::time::{Duration, Instant};

#[test]
fn formatting_keeps_history_role_and_literal_source_independent() {
    let mut view = Transcript::default();
    view.push_with_presentation(
        Role::History,
        "**saved answer**",
        Presentation::AssistantMarkdown,
    );
    assert_eq!(view.render_markdown(80, false), ["History: saved answer"]);
    assert_eq!(view.render(80), ["History: **saved answer**"]);
    view.push(Role::History, "**default history stays literal**");
    view.push_with_presentation(Role::User, "**literal user**", Presentation::Literal);
    let text = view.render_markdown(120, false).join("\n");
    assert!(text.contains("History: **default history stays literal**"));
    assert!(text.contains("You: **literal user**"));
}

#[test]
fn history_can_keep_human_markers_without_becoming_a_current_user() {
    let source = "3) first\n7) second\n\nEscaped \\*literal\\*";
    let mut human = Transcript::default();
    human.push_with_presentation(Role::History, source, Presentation::HumanMarkdown);
    let mut assistant = Transcript::default();
    assistant.push_with_presentation(Role::History, source, Presentation::AssistantMarkdown);
    let h = human.render_markdown(120, false).join("\n");
    let a = assistant.render_markdown(120, false).join("\n");
    assert!(h.contains("3) first") && h.contains("7) second") && h.contains("\\*literal\\*"));
    assert!(a.contains("3. first") && a.contains("4. second") && a.contains("*literal*"));
    assert!(!h.contains("You:") && !a.contains("Assistant:"));
    assert_eq!(human.render(120), assistant.render(120));
}

#[test]
fn grouped_fragments_and_saved_blocks_keep_identical_rows_and_annotations() {
    let text = "**saved** e\u{301} 👩\u{200d}💻 界\n\n3) item\n7) next";
    let mut saved = Transcript::default();
    saved.push_group_with_presentation(7, Role::History, text, Presentation::HumanMarkdown);
    let mut stream = Transcript::default();
    for ch in text.chars() {
        stream.stream_group_with_presentation(
            7,
            Role::History,
            &ch.to_string(),
            Presentation::HumanMarkdown,
        );
    }
    stream.finish();
    for view in [&mut saved, &mut stream] {
        assert!(view.set_annotation(7, Role::User, "**literal annotation**"));
    }
    for width in [8, 23, 80] {
        assert_eq!(saved.render(width), stream.render(width));
        for color in [false, true] {
            assert_eq!(
                saved.render_markdown(width, color),
                stream.render_markdown(width, color)
            );
        }
    }
    assert!(
        saved
            .render_markdown(120, false)
            .join("\n")
            .contains("You: **literal annotation**")
    );
}

#[test]
fn annotations_stay_literal_for_markdown_capable_roles() {
    let mut view = Transcript::default();
    view.push_group_with_presentation(
        1,
        Role::History,
        "**body**",
        Presentation::AssistantMarkdown,
    );
    for role in [Role::User, Role::Assistant, Role::Thinking, Role::Notice] {
        assert!(view.set_annotation(1, role, "**annotation**"));
        let rows = view.render_markdown(120, false).join("\n");
        assert!(rows.contains("History: body") && rows.contains("**annotation**"));
    }
}

#[test]
fn stream_presentation_changes_split_channels_and_preserve_source() {
    let mut view = Transcript::default();
    view.stream_with_presentation(
        Role::History,
        "**formatted**",
        Presentation::AssistantMarkdown,
    );
    view.stream_with_presentation(Role::History, "**literal**", Presentation::Literal);
    view.stream_role(Role::History, " plus default");
    assert_eq!(
        view.render_markdown(120, false),
        ["History: formatted", "History: **literal** plus default"]
    );
    assert_eq!(
        view.render(120),
        [
            "History: **formatted**",
            "History: **literal** plus default"
        ]
    );
}

#[test]
fn preview_visibility_and_clipping_keep_frontend_presentation() {
    let mut view = Transcript::default();
    let text = "**first**\n*second*";
    view.push_with_presentation(Role::History, text, Presentation::AssistantMarkdown);
    view.set_role_line_limit(Role::History, Some(1));
    let preview = view.render_markdown(80, false).join("\n");
    assert!(
        preview.contains("History: first")
            && preview.contains("1 more lines")
            && !preview.contains("second")
    );
    view.set_role_line_limit(Role::History, None);
    view.set_role_hidden(Role::History, true);
    assert!(view.render_markdown(80, false).is_empty());
    view.set_role_hidden(Role::History, false);
    view.set_role_collapsed(Role::History, true);
    assert_eq!(view.render_markdown(80, false), ["History: [hidden]"]);
    view.set_role_collapsed(Role::History, false);
    assert!(
        view.render_markdown(80, false)
            .join("\n")
            .contains("second")
    );
    assert_eq!(view.blocks[0].text, text);
    view.clear();
    view.stream_with_presentation(
        Role::History,
        &"界".repeat(MAX_BYTES),
        Presentation::AssistantMarkdown,
    );
    assert!(view.blocks[0].clipped);
    assert_eq!(view.render_markdown(80, false), view.render(80));
    assert_eq!(view.blocks[0].presentation, Presentation::AssistantMarkdown);
}

#[test]
fn explicitly_formatted_notices_have_no_empty_label_and_respect_cell_width() {
    let mut view = Transcript::default();
    view.push_with_presentation(
        Role::Notice,
        "**bold** e\u{301}界",
        Presentation::AssistantMarkdown,
    );
    assert_eq!(view.render_markdown(80, false), ["bold e\u{301}界"]);
    for width in 0..=40 {
        assert!(
            view.render_markdown(width, false)
                .iter()
                .all(|row| row.width() <= width.max(1))
        );
    }
}

#[test]
fn live_history_code_matches_completed_colors_and_discards_old_frames() {
    let mut view = Transcript::default();
    view.push_with_presentation(
        Role::History,
        "```rust\nfn main() { let x = 42; }\n```",
        Presentation::AssistantMarkdown,
    );
    let _ = view.render_markdown_live(100, true);
    let started = Instant::now();
    while !view.render_updates() {
        assert!(started.elapsed() < Duration::from_secs(30));
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(
        view.render_markdown_live(100, true),
        view.render_markdown(100, true)
    );
    view.clear();
    view.push(Role::History, "**literal replacement**");
    assert_eq!(
        view.render_markdown_live(100, true),
        view.render_markdown(100, true)
    );
}
