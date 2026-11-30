use super::*;

fn palette(user_background: u8) -> Theme {
    let foreground = std::array::from_fn(|index| Color::Indexed((80 + index) as u8));
    let mut background = std::array::from_fn(|index| Color::Indexed((20 + index) as u8));
    background[Background::UserMessageBg as usize] = Color::Indexed(user_background);
    Theme::colors(Colors::new(
        foreground,
        background,
        crate::ColorMode::TrueColor,
    ))
}
fn plain(value: &str) -> String {
    let mut text = String::new();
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
            text.push(ch);
        }
    }
    text
}

#[test]
fn original_markdown_slots_style_their_components_without_changing_plain_text() {
    let theme = palette(17);
    let Theme::Colors(colors) = &theme else {
        unreachable!()
    };
    let mut view = Transcript::default();
    view.push(Role::Assistant,"# Heading\n\n[link](https://example.invalid) and `inline`\n\n> quoted\n\n---\n\n- item\n\n```unknown-reference\nblock\n```");
    let expected = view.render_markdown(90, false);
    let literal = view.render(90);
    view.set_theme(theme.clone());
    let rendered = view.render_markdown(90, true);
    let text = rendered.join("\n");
    for slot in [
        Foreground::MdHeading,
        Foreground::MdLink,
        Foreground::MdLinkUrl,
        Foreground::MdCode,
        Foreground::MdCodeBlock,
        Foreground::MdCodeBlockBorder,
        Foreground::MdQuote,
        Foreground::MdQuoteBorder,
        Foreground::MdHr,
        Foreground::MdListBullet,
    ] {
        assert!(
            text.contains(colors.foreground_codes(slot)),
            "Missing semantic Markdown slot: {}",
            slot.name()
        );
    }
    assert_eq!(
        rendered.iter().map(|row| plain(row)).collect::<Vec<_>>(),
        expected
    );
    assert_eq!(view.render_markdown(90, false), expected);
    assert_eq!(view.render(90), literal);
}

#[test]
fn message_backgrounds_follow_trusted_roles_and_keep_style_resets_inside_the_message() {
    let theme = palette(17);
    let Theme::Colors(colors) = &theme else {
        unreachable!()
    };
    for (role, foreground, background) in [
        (
            Role::User,
            Foreground::UserMessageText,
            Some(Background::UserMessageBg),
        ),
        (Role::Assistant, Foreground::Text, None),
        (Role::Thinking, Foreground::ThinkingText, None),
        (
            Role::Tool,
            Foreground::ToolOutput,
            Some(Background::ToolPendingBg),
        ),
        (
            Role::Result,
            Foreground::ToolOutput,
            Some(Background::ToolSuccessBg),
        ),
        (
            Role::ToolError,
            Foreground::ToolOutput,
            Some(Background::ToolErrorBg),
        ),
        (Role::History, Foreground::Dim, None),
        (
            Role::Notice,
            Foreground::CustomMessageText,
            Some(Background::CustomMessageBg),
        ),
        (Role::Diagnostic, Foreground::Warning, None),
    ] {
        let mut view = Transcript::default();
        view.push(role, "Tool error: **body** e\u{301} 👩‍💻\n\x1b[2J literal");
        let before = view.blocks[0].text.clone();
        let expected = view.render_markdown(70, false);
        view.set_theme(theme.clone());
        let rendered = view.render_markdown(70, true);
        let text = rendered.join("\n");
        assert!(text.contains(colors.foreground_sgr(foreground)));
        if let Some(slot) = background {
            assert!(text.contains(colors.background_sgr(slot)));
        } else {
            for &slot in Background::ALL {
                assert!(!text.contains(colors.background_sgr(slot)));
            }
        }
        assert_eq!(
            rendered
                .iter()
                .map(|row| plain(row).trim_end().to_owned())
                .collect::<Vec<_>>(),
            expected
                .iter()
                .map(|row| row.trim_end().to_owned())
                .collect::<Vec<_>>()
        );
        assert_eq!(view.blocks[0].text, before);
    }
    let mut user = Transcript::default();
    user.push(
        Role::User,
        "# Heading\n\n**bold** and `inline` with [link](url)",
    );
    user.set_theme(theme.clone());
    for line in user.render_markdown(90, true) {
        let middle = line
            .strip_prefix(theme.base_sgr())
            .unwrap()
            .strip_suffix(theme.base_sgr())
            .unwrap();
        assert!(
            !middle.contains(theme.base_sgr()),
            "Markdown reset escaped the message background"
        );
    }
}

#[test]
fn literal_role_colors_leave_plain_calls_unchanged_and_bound_canvas_padding() {
    let mut view = Transcript::default();
    view.push(Role::User, "**literal** [link](url) e\u{301}");
    let expected = view.render(40);
    view.set_theme(palette(17));
    assert_eq!(view.render_literal(40, false), expected);
    assert_eq!(view.render(40), expected);
    assert_eq!(
        view.render_literal(40, true)
            .iter()
            .map(|row| plain(row).trim_end().to_owned())
            .collect::<Vec<_>>(),
        expected
            .iter()
            .map(|row| row.trim_end().to_owned())
            .collect::<Vec<_>>()
    );
    let huge = view.render_literal(usize::MAX, true);
    assert!(huge.iter().map(String::len).sum::<usize>() < MAX_BYTES + 16384);
}

#[test]
fn pending_colored_messages_repaint_after_palette_replacement_without_stale_backgrounds() {
    let mut view = Transcript::default();
    view.push(Role::User, "**request** 界");
    view.stream("```rust\nfn main() {}\n```\n");
    view.set_theme(palette(17));
    let _ = view.render_markdown_live(50, true);
    view.set_theme(palette(18));
    view.stream("tail e\u{301}");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let ready = loop {
        view.render_updates();
        let rows = view.render_markdown_live(50, true);
        if rows == view.render_markdown(50, true) {
            break rows;
        }
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    assert!(ready.iter().any(|row| row.contains("\x1b[48;5;18m")));
    assert!(!ready.iter().any(|row| row.contains("\x1b[48;5;17m")));
    assert!(
        view.render_markdown(50, false)
            .iter()
            .all(|row| !row.contains('\x1b'))
    );
}
