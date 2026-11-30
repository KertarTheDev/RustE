use local_agent_terminal::{
    editor::wrap,
    transcript::{Presentation, Role, Transcript},
};

#[test]
fn public_wrap_keeps_wide_fallbacks_on_the_current_logical_line() {
    for width in [0, 1] {
        for (source, expected) in [
            ("界", vec!["?"]),
            ("👩\u{200d}💻", vec!["?"]),
            ("界abc", vec!["?", "a", "b", "c"]),
            ("a\n界", vec!["a", "?"]),
            ("界\n", vec!["?", ""]),
            ("界\n界", vec!["?", "?"]),
            ("a\n\n界", vec!["a", "", "?"]),
            ("", vec![""]),
            ("\n", vec!["", ""]),
        ] {
            assert_eq!(wrap(source, width), expected, "{source:?}, width={width}");
        }
    }
    assert_eq!(wrap("界x", 2), ["界", "x"]);
    assert_eq!(wrap("👩\u{200d}💻x", 2), ["👩\u{200d}💻", "x"]);
}

#[test]
fn short_inline_labels_still_wrap_wide_glyphs_to_the_continuation() {
    for (role, width, label) in [(Role::User, 6, "You: "), (Role::Tool, 7, "Tool: ")] {
        for source in ["界", "👩\u{200d}💻"] {
            let mut view = Transcript::default();
            view.push_with_presentation(role, source, Presentation::Literal);
            let expected = [label.to_owned(), format!("  │ {source}")];
            assert_eq!(view.render(width), expected);
            assert_eq!(view.render_literal(width, false), expected);
            assert_eq!(view.render_markdown(width, false), expected);
            assert_eq!(view.render_markdown_live(width, false), expected);
        }
    }
}

#[test]
fn unlabelled_notice_views_do_not_add_a_blank_row_before_the_fallback() {
    for source in ["界", "👩\u{200d}💻"] {
        let mut view = Transcript::default();
        view.push(Role::Notice, source);
        for width in [0, 1] {
            assert_eq!(view.render(width), ["?"]);
            assert_eq!(view.render_literal(width, false), ["?"]);
            assert_eq!(view.render_markdown(width, false), ["?"]);
            assert_eq!(view.render_markdown_live(width, false), ["?"]);
        }
    }
}

#[test]
fn literal_gutters_preserve_real_empty_lines_without_inventing_new_ones() {
    let mut view = Transcript::default();
    view.push(Role::Assistant, "界\n\n界");
    let expected = ["Assis", "tant:", "  │ ?", "  │ ", "  │ ?"];
    assert_eq!(view.render(5), expected);
    assert_eq!(view.render_literal(5, false), expected);
    let mut narrow = Transcript::default();
    narrow.push(Role::Assistant, "界");
    assert_eq!(
        narrow.render(1),
        ["A", "s", "s", "i", "s", "t", "a", "n", "t", ":", "?"]
    );
    for source in ["界", "👩\u{200d}💻"] {
        let mut view = Transcript::default();
        view.push(Role::Assistant, source);
        assert_eq!(
            view.render(12),
            ["Assistant: ".to_owned(), format!("  │ {source}")]
        );
    }
}
