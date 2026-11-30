// Frozen outputs from actual pinned Pi schema/loader/color methods, not native output.
// Source fixture SHA-256: 8264c2b4d952516bf0f72139eb7a3efe1762d311dc47926bd11bffaf370fb0fc.
// Pi 0.85.1 at 71dca871bc80b6bc97be37f0ca3189399d651fff; retain Pi-MIT.txt.
use super::*;

#[test]
fn indexed_and_terminal_default_colors_keep_their_authored_form() {
    for mode in [ColorMode::TrueColor, ColorMode::Ansi256] {
        assert_eq!(Color::Default.foreground_sgr(mode), "\x1b[39m");
        assert_eq!(Color::Default.background_sgr(mode), "\x1b[49m");
        for index in 0..=u8::MAX {
            assert_eq!(
                Color::Indexed(index).foreground_sgr(mode),
                format!("\x1b[38;5;{index}m")
            );
            assert_eq!(
                Color::Indexed(index).background_sgr(mode),
                format!("\x1b[48;5;{index}m")
            );
        }
    }
}

#[test]
fn semantic_slot_names_have_exact_complete_typed_round_trips() {
    assert_eq!(Foreground::COUNT, 49);
    assert_eq!(Background::COUNT, 7);
    let mut names = std::collections::BTreeSet::new();
    for &slot in Foreground::ALL {
        assert!(names.insert(slot.name()));
        assert_eq!(Foreground::from_name(slot.name()), Some(slot));
        assert!(Background::from_name(slot.name()).is_none());
    }
    for &slot in Background::ALL {
        assert!(names.insert(slot.name()));
        assert_eq!(Background::from_name(slot.name()), Some(slot));
        assert!(Foreground::from_name(slot.name()).is_none());
    }
    for name in ["", "Text", "unknown-color"] {
        assert!(Foreground::from_name(name).is_none());
        assert!(Background::from_name(name).is_none());
    }
}

#[test]
fn semantic_base_and_shared_snapshots_preserve_default_background_and_values() {
    fn shared<T: Send + Sync>() {}
    shared::<Colors>();
    let mut foreground = [Color::Default; Foreground::COUNT];
    let mut background = [Color::Default; Background::COUNT];
    foreground[Foreground::Text as usize] = Color::Indexed(17);
    foreground[Foreground::Accent as usize] = Rgb::new(18, 52, 86).into();
    background[Background::SelectedBg as usize] = Color::Indexed(42);
    let colors = Colors::new(foreground, background, ColorMode::TrueColor);
    assert_eq!(colors.mode(), ColorMode::TrueColor);
    assert_eq!(
        colors.foreground(Foreground::Accent),
        Color::Rgb(Rgb::new(18, 52, 86))
    );
    assert_eq!(
        colors.background(Background::SelectedBg),
        Color::Indexed(42)
    );
    assert_eq!(colors.base_sgr(), "\x1b[0;38;5;17;49m");
    let theme = crate::Theme::colors(colors);
    assert_eq!(theme.base_sgr(), "\x1b[0;38;5;17;49m");
    assert_eq!(theme.clone(), theme);
    assert_ne!(
        theme,
        crate::Theme::colors(Colors::new(foreground, background, ColorMode::Ansi256))
    );
}

#[test]
fn all_semantic_color_slots_match_original_methods_in_both_modes() {
    let mut compared = 0;
    {
        // dark / truecolor
        let colors = Colors::new(
            [
                Color::Rgb(Rgb::new(138, 190, 183)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(95, 135, 255)),
                Color::Rgb(Rgb::new(0, 215, 255)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(149, 117, 205)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(102, 102, 102)),
                Color::Rgb(Rgb::new(204, 102, 102)),
                Color::Rgb(Rgb::new(138, 190, 183)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(240, 198, 116)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(129, 162, 190)),
                Color::Rgb(Rgb::new(102, 102, 102)),
                Color::Rgb(Rgb::new(138, 190, 183)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(106, 153, 85)),
                Color::Rgb(Rgb::new(220, 220, 170)),
                Color::Rgb(Rgb::new(86, 156, 214)),
                Color::Rgb(Rgb::new(181, 206, 168)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(206, 145, 120)),
                Color::Rgb(Rgb::new(78, 201, 176)),
                Color::Rgb(Rgb::new(156, 220, 254)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(178, 148, 187)),
                Color::Rgb(Rgb::new(95, 135, 175)),
                Color::Rgb(Rgb::new(255, 95, 255)),
                Color::Rgb(Rgb::new(129, 162, 190)),
                Color::Rgb(Rgb::new(110, 110, 110)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(209, 131, 232)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(204, 102, 102)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(255, 255, 0)),
            ],
            [
                Color::Rgb(Rgb::new(58, 58, 74)),
                Color::Rgb(Rgb::new(58, 58, 74)),
                Color::Rgb(Rgb::new(52, 53, 65)),
                Color::Rgb(Rgb::new(45, 40, 56)),
                Color::Rgb(Rgb::new(40, 40, 50)),
                Color::Rgb(Rgb::new(40, 50, 40)),
                Color::Rgb(Rgb::new(60, 40, 40)),
            ],
            ColorMode::TrueColor,
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Accent),
            "\x1b[38;2;138;190;183m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BashMode),
            "\x1b[38;2;181;189;104m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Border),
            "\x1b[38;2;95;135;255m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderAccent),
            "\x1b[38;2;0;215;255m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderMuted),
            "\x1b[38;2;80;80;80m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageLabel),
            "\x1b[38;2;149;117;205m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageText),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Dim),
            "\x1b[38;2;102;102;102m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Error),
            "\x1b[38;2;204;102;102m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCode),
            "\x1b[38;2;138;190;183m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlock),
            "\x1b[38;2;181;189;104m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlockBorder),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdHeading),
            "\x1b[38;2;240;198;116m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdHr),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdLink),
            "\x1b[38;2;129;162;190m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdLinkUrl),
            "\x1b[38;2;102;102;102m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdListBullet),
            "\x1b[38;2;138;190;183m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdQuote),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdQuoteBorder),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Muted),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarThumb),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarTrack),
            "\x1b[38;2;80;80;80m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SearchMatchText),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Success),
            "\x1b[38;2;181;189;104m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxComment),
            "\x1b[38;2;106;153;85m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxFunction),
            "\x1b[38;2;220;220;170m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxKeyword),
            "\x1b[38;2;86;156;214m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxNumber),
            "\x1b[38;2;181;206;168m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxOperator),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxPunctuation),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxString),
            "\x1b[38;2;206;145;120m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxType),
            "\x1b[38;2;78;201;176m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxVariable),
            "\x1b[38;2;156;220;254m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Text),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingHigh),
            "\x1b[38;2;178;148;187m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingLow),
            "\x1b[38;2;95;135;175m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMax),
            "\x1b[38;2;255;95;255m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMedium),
            "\x1b[38;2;129;162;190m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMinimal),
            "\x1b[38;2;110;110;110m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingOff),
            "\x1b[38;2;80;80;80m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingText),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingXhigh),
            "\x1b[38;2;209;131;232m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffAdded),
            "\x1b[38;2;181;189;104m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffContext),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffRemoved),
            "\x1b[38;2;204;102;102m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolOutput),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolTitle),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::UserMessageText),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Warning),
            "\x1b[38;2;255;255;0m"
        );
        assert_eq!(
            colors.background_sgr(Background::SelectedBg),
            "\x1b[48;2;58;58;74m"
        );
        assert_eq!(
            colors.background_sgr(Background::SearchMatchBg),
            "\x1b[48;2;58;58;74m"
        );
        assert_eq!(
            colors.background_sgr(Background::UserMessageBg),
            "\x1b[48;2;52;53;65m"
        );
        assert_eq!(
            colors.background_sgr(Background::CustomMessageBg),
            "\x1b[48;2;45;40;56m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolPendingBg),
            "\x1b[48;2;40;40;50m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolSuccessBg),
            "\x1b[48;2;40;50;40m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolErrorBg),
            "\x1b[48;2;60;40;40m"
        );
        compared += Foreground::COUNT + Background::COUNT;
    }
    {
        // dark / 256color
        let colors = Colors::new(
            [
                Color::Rgb(Rgb::new(138, 190, 183)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(95, 135, 255)),
                Color::Rgb(Rgb::new(0, 215, 255)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(149, 117, 205)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(102, 102, 102)),
                Color::Rgb(Rgb::new(204, 102, 102)),
                Color::Rgb(Rgb::new(138, 190, 183)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(240, 198, 116)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(129, 162, 190)),
                Color::Rgb(Rgb::new(102, 102, 102)),
                Color::Rgb(Rgb::new(138, 190, 183)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(106, 153, 85)),
                Color::Rgb(Rgb::new(220, 220, 170)),
                Color::Rgb(Rgb::new(86, 156, 214)),
                Color::Rgb(Rgb::new(181, 206, 168)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(206, 145, 120)),
                Color::Rgb(Rgb::new(78, 201, 176)),
                Color::Rgb(Rgb::new(156, 220, 254)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(178, 148, 187)),
                Color::Rgb(Rgb::new(95, 135, 175)),
                Color::Rgb(Rgb::new(255, 95, 255)),
                Color::Rgb(Rgb::new(129, 162, 190)),
                Color::Rgb(Rgb::new(110, 110, 110)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(209, 131, 232)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(204, 102, 102)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(255, 255, 0)),
            ],
            [
                Color::Rgb(Rgb::new(58, 58, 74)),
                Color::Rgb(Rgb::new(58, 58, 74)),
                Color::Rgb(Rgb::new(52, 53, 65)),
                Color::Rgb(Rgb::new(45, 40, 56)),
                Color::Rgb(Rgb::new(40, 40, 50)),
                Color::Rgb(Rgb::new(40, 50, 40)),
                Color::Rgb(Rgb::new(60, 40, 40)),
            ],
            ColorMode::Ansi256,
        );
        assert_eq!(colors.foreground_sgr(Foreground::Accent), "\x1b[38;5;109m");
        assert_eq!(
            colors.foreground_sgr(Foreground::BashMode),
            "\x1b[38;5;143m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Border), "\x1b[38;5;69m");
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderAccent),
            "\x1b[38;5;45m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderMuted),
            "\x1b[38;5;239m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageLabel),
            "\x1b[38;5;104m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageText),
            "\x1b[38;5;188m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Dim), "\x1b[38;5;241m");
        assert_eq!(colors.foreground_sgr(Foreground::Error), "\x1b[38;5;167m");
        assert_eq!(colors.foreground_sgr(Foreground::MdCode), "\x1b[38;5;109m");
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlock),
            "\x1b[38;5;143m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlockBorder),
            "\x1b[38;5;244m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdHeading),
            "\x1b[38;5;222m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::MdHr), "\x1b[38;5;244m");
        assert_eq!(colors.foreground_sgr(Foreground::MdLink), "\x1b[38;5;109m");
        assert_eq!(
            colors.foreground_sgr(Foreground::MdLinkUrl),
            "\x1b[38;5;241m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdListBullet),
            "\x1b[38;5;109m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::MdQuote), "\x1b[38;5;244m");
        assert_eq!(
            colors.foreground_sgr(Foreground::MdQuoteBorder),
            "\x1b[38;5;244m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Muted), "\x1b[38;5;244m");
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarThumb),
            "\x1b[38;5;188m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarTrack),
            "\x1b[38;5;239m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SearchMatchText),
            "\x1b[38;5;188m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Success), "\x1b[38;5;143m");
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxComment),
            "\x1b[38;5;65m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxFunction),
            "\x1b[38;5;187m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxKeyword),
            "\x1b[38;5;74m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxNumber),
            "\x1b[38;5;151m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxOperator),
            "\x1b[38;5;188m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxPunctuation),
            "\x1b[38;5;188m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxString),
            "\x1b[38;5;174m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxType),
            "\x1b[38;5;79m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxVariable),
            "\x1b[38;5;153m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Text), "\x1b[38;5;188m");
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingHigh),
            "\x1b[38;5;139m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingLow),
            "\x1b[38;5;67m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMax),
            "\x1b[38;5;207m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMedium),
            "\x1b[38;5;109m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMinimal),
            "\x1b[38;5;242m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingOff),
            "\x1b[38;5;239m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingText),
            "\x1b[38;5;244m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingXhigh),
            "\x1b[38;5;176m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffAdded),
            "\x1b[38;5;143m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffContext),
            "\x1b[38;5;244m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffRemoved),
            "\x1b[38;5;167m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolOutput),
            "\x1b[38;5;244m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolTitle),
            "\x1b[38;5;188m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::UserMessageText),
            "\x1b[38;5;188m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Warning), "\x1b[38;5;226m");
        assert_eq!(
            colors.background_sgr(Background::SelectedBg),
            "\x1b[48;5;59m"
        );
        assert_eq!(
            colors.background_sgr(Background::SearchMatchBg),
            "\x1b[48;5;59m"
        );
        assert_eq!(
            colors.background_sgr(Background::UserMessageBg),
            "\x1b[48;5;59m"
        );
        assert_eq!(
            colors.background_sgr(Background::CustomMessageBg),
            "\x1b[48;5;17m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolPendingBg),
            "\x1b[48;5;17m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolSuccessBg),
            "\x1b[48;5;22m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolErrorBg),
            "\x1b[48;5;52m"
        );
        compared += Foreground::COUNT + Background::COUNT;
    }
    {
        // light / truecolor
        let colors = Colors::new(
            [
                Color::Rgb(Rgb::new(90, 128, 128)),
                Color::Rgb(Rgb::new(88, 132, 88)),
                Color::Rgb(Rgb::new(84, 125, 167)),
                Color::Rgb(Rgb::new(90, 128, 128)),
                Color::Rgb(Rgb::new(176, 176, 176)),
                Color::Rgb(Rgb::new(126, 87, 194)),
                Color::Rgb(Rgb::new(31, 35, 40)),
                Color::Rgb(Rgb::new(118, 118, 118)),
                Color::Rgb(Rgb::new(170, 85, 85)),
                Color::Rgb(Rgb::new(90, 128, 128)),
                Color::Rgb(Rgb::new(88, 132, 88)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(154, 115, 38)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(84, 125, 167)),
                Color::Rgb(Rgb::new(118, 118, 118)),
                Color::Rgb(Rgb::new(88, 132, 88)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(31, 35, 40)),
                Color::Rgb(Rgb::new(176, 176, 176)),
                Color::Rgb(Rgb::new(31, 35, 40)),
                Color::Rgb(Rgb::new(88, 132, 88)),
                Color::Rgb(Rgb::new(0, 128, 0)),
                Color::Rgb(Rgb::new(121, 94, 38)),
                Color::Rgb(Rgb::new(0, 0, 255)),
                Color::Rgb(Rgb::new(9, 134, 88)),
                Color::Rgb(Rgb::new(0, 0, 0)),
                Color::Rgb(Rgb::new(0, 0, 0)),
                Color::Rgb(Rgb::new(163, 21, 21)),
                Color::Rgb(Rgb::new(38, 127, 153)),
                Color::Rgb(Rgb::new(0, 16, 128)),
                Color::Rgb(Rgb::new(31, 35, 40)),
                Color::Rgb(Rgb::new(135, 95, 135)),
                Color::Rgb(Rgb::new(84, 125, 167)),
                Color::Rgb(Rgb::new(175, 0, 95)),
                Color::Rgb(Rgb::new(90, 128, 128)),
                Color::Rgb(Rgb::new(118, 118, 118)),
                Color::Rgb(Rgb::new(176, 176, 176)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(139, 0, 139)),
                Color::Rgb(Rgb::new(88, 132, 88)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(170, 85, 85)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(31, 35, 40)),
                Color::Rgb(Rgb::new(31, 35, 40)),
                Color::Rgb(Rgb::new(154, 115, 38)),
            ],
            [
                Color::Rgb(Rgb::new(208, 208, 224)),
                Color::Rgb(Rgb::new(208, 208, 224)),
                Color::Rgb(Rgb::new(232, 232, 232)),
                Color::Rgb(Rgb::new(237, 231, 246)),
                Color::Rgb(Rgb::new(232, 232, 240)),
                Color::Rgb(Rgb::new(232, 240, 232)),
                Color::Rgb(Rgb::new(240, 232, 232)),
            ],
            ColorMode::TrueColor,
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Accent),
            "\x1b[38;2;90;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BashMode),
            "\x1b[38;2;88;132;88m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Border),
            "\x1b[38;2;84;125;167m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderAccent),
            "\x1b[38;2;90;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderMuted),
            "\x1b[38;2;176;176;176m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageLabel),
            "\x1b[38;2;126;87;194m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageText),
            "\x1b[38;2;31;35;40m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Dim),
            "\x1b[38;2;118;118;118m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Error),
            "\x1b[38;2;170;85;85m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCode),
            "\x1b[38;2;90;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlock),
            "\x1b[38;2;88;132;88m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlockBorder),
            "\x1b[38;2;108;108;108m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdHeading),
            "\x1b[38;2;154;115;38m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdHr),
            "\x1b[38;2;108;108;108m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdLink),
            "\x1b[38;2;84;125;167m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdLinkUrl),
            "\x1b[38;2;118;118;118m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdListBullet),
            "\x1b[38;2;88;132;88m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdQuote),
            "\x1b[38;2;108;108;108m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdQuoteBorder),
            "\x1b[38;2;108;108;108m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Muted),
            "\x1b[38;2;108;108;108m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarThumb),
            "\x1b[38;2;31;35;40m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarTrack),
            "\x1b[38;2;176;176;176m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SearchMatchText),
            "\x1b[38;2;31;35;40m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Success),
            "\x1b[38;2;88;132;88m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxComment),
            "\x1b[38;2;0;128;0m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxFunction),
            "\x1b[38;2;121;94;38m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxKeyword),
            "\x1b[38;2;0;0;255m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxNumber),
            "\x1b[38;2;9;134;88m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxOperator),
            "\x1b[38;2;0;0;0m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxPunctuation),
            "\x1b[38;2;0;0;0m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxString),
            "\x1b[38;2;163;21;21m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxType),
            "\x1b[38;2;38;127;153m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxVariable),
            "\x1b[38;2;0;16;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Text),
            "\x1b[38;2;31;35;40m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingHigh),
            "\x1b[38;2;135;95;135m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingLow),
            "\x1b[38;2;84;125;167m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMax),
            "\x1b[38;2;175;0;95m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMedium),
            "\x1b[38;2;90;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMinimal),
            "\x1b[38;2;118;118;118m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingOff),
            "\x1b[38;2;176;176;176m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingText),
            "\x1b[38;2;108;108;108m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingXhigh),
            "\x1b[38;2;139;0;139m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffAdded),
            "\x1b[38;2;88;132;88m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffContext),
            "\x1b[38;2;108;108;108m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffRemoved),
            "\x1b[38;2;170;85;85m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolOutput),
            "\x1b[38;2;108;108;108m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolTitle),
            "\x1b[38;2;31;35;40m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::UserMessageText),
            "\x1b[38;2;31;35;40m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Warning),
            "\x1b[38;2;154;115;38m"
        );
        assert_eq!(
            colors.background_sgr(Background::SelectedBg),
            "\x1b[48;2;208;208;224m"
        );
        assert_eq!(
            colors.background_sgr(Background::SearchMatchBg),
            "\x1b[48;2;208;208;224m"
        );
        assert_eq!(
            colors.background_sgr(Background::UserMessageBg),
            "\x1b[48;2;232;232;232m"
        );
        assert_eq!(
            colors.background_sgr(Background::CustomMessageBg),
            "\x1b[48;2;237;231;246m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolPendingBg),
            "\x1b[48;2;232;232;240m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolSuccessBg),
            "\x1b[48;2;232;240;232m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolErrorBg),
            "\x1b[48;2;240;232;232m"
        );
        compared += Foreground::COUNT + Background::COUNT;
    }
    {
        // light / 256color
        let colors = Colors::new(
            [
                Color::Rgb(Rgb::new(90, 128, 128)),
                Color::Rgb(Rgb::new(88, 132, 88)),
                Color::Rgb(Rgb::new(84, 125, 167)),
                Color::Rgb(Rgb::new(90, 128, 128)),
                Color::Rgb(Rgb::new(176, 176, 176)),
                Color::Rgb(Rgb::new(126, 87, 194)),
                Color::Rgb(Rgb::new(31, 35, 40)),
                Color::Rgb(Rgb::new(118, 118, 118)),
                Color::Rgb(Rgb::new(170, 85, 85)),
                Color::Rgb(Rgb::new(90, 128, 128)),
                Color::Rgb(Rgb::new(88, 132, 88)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(154, 115, 38)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(84, 125, 167)),
                Color::Rgb(Rgb::new(118, 118, 118)),
                Color::Rgb(Rgb::new(88, 132, 88)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(31, 35, 40)),
                Color::Rgb(Rgb::new(176, 176, 176)),
                Color::Rgb(Rgb::new(31, 35, 40)),
                Color::Rgb(Rgb::new(88, 132, 88)),
                Color::Rgb(Rgb::new(0, 128, 0)),
                Color::Rgb(Rgb::new(121, 94, 38)),
                Color::Rgb(Rgb::new(0, 0, 255)),
                Color::Rgb(Rgb::new(9, 134, 88)),
                Color::Rgb(Rgb::new(0, 0, 0)),
                Color::Rgb(Rgb::new(0, 0, 0)),
                Color::Rgb(Rgb::new(163, 21, 21)),
                Color::Rgb(Rgb::new(38, 127, 153)),
                Color::Rgb(Rgb::new(0, 16, 128)),
                Color::Rgb(Rgb::new(31, 35, 40)),
                Color::Rgb(Rgb::new(135, 95, 135)),
                Color::Rgb(Rgb::new(84, 125, 167)),
                Color::Rgb(Rgb::new(175, 0, 95)),
                Color::Rgb(Rgb::new(90, 128, 128)),
                Color::Rgb(Rgb::new(118, 118, 118)),
                Color::Rgb(Rgb::new(176, 176, 176)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(139, 0, 139)),
                Color::Rgb(Rgb::new(88, 132, 88)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(170, 85, 85)),
                Color::Rgb(Rgb::new(108, 108, 108)),
                Color::Rgb(Rgb::new(31, 35, 40)),
                Color::Rgb(Rgb::new(31, 35, 40)),
                Color::Rgb(Rgb::new(154, 115, 38)),
            ],
            [
                Color::Rgb(Rgb::new(208, 208, 224)),
                Color::Rgb(Rgb::new(208, 208, 224)),
                Color::Rgb(Rgb::new(232, 232, 232)),
                Color::Rgb(Rgb::new(237, 231, 246)),
                Color::Rgb(Rgb::new(232, 232, 240)),
                Color::Rgb(Rgb::new(232, 240, 232)),
                Color::Rgb(Rgb::new(240, 232, 232)),
            ],
            ColorMode::Ansi256,
        );
        assert_eq!(colors.foreground_sgr(Foreground::Accent), "\x1b[38;5;66m");
        assert_eq!(colors.foreground_sgr(Foreground::BashMode), "\x1b[38;5;65m");
        assert_eq!(colors.foreground_sgr(Foreground::Border), "\x1b[38;5;67m");
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderAccent),
            "\x1b[38;5;66m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderMuted),
            "\x1b[38;5;145m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageLabel),
            "\x1b[38;5;97m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageText),
            "\x1b[38;5;235m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Dim), "\x1b[38;5;243m");
        assert_eq!(colors.foreground_sgr(Foreground::Error), "\x1b[38;5;131m");
        assert_eq!(colors.foreground_sgr(Foreground::MdCode), "\x1b[38;5;66m");
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlock),
            "\x1b[38;5;65m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlockBorder),
            "\x1b[38;5;242m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdHeading),
            "\x1b[38;5;94m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::MdHr), "\x1b[38;5;242m");
        assert_eq!(colors.foreground_sgr(Foreground::MdLink), "\x1b[38;5;67m");
        assert_eq!(
            colors.foreground_sgr(Foreground::MdLinkUrl),
            "\x1b[38;5;243m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdListBullet),
            "\x1b[38;5;65m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::MdQuote), "\x1b[38;5;242m");
        assert_eq!(
            colors.foreground_sgr(Foreground::MdQuoteBorder),
            "\x1b[38;5;242m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Muted), "\x1b[38;5;242m");
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarThumb),
            "\x1b[38;5;235m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarTrack),
            "\x1b[38;5;145m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SearchMatchText),
            "\x1b[38;5;235m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Success), "\x1b[38;5;65m");
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxComment),
            "\x1b[38;5;28m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxFunction),
            "\x1b[38;5;94m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxKeyword),
            "\x1b[38;5;21m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxNumber),
            "\x1b[38;5;29m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxOperator),
            "\x1b[38;5;16m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxPunctuation),
            "\x1b[38;5;16m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxString),
            "\x1b[38;5;124m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxType),
            "\x1b[38;5;30m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxVariable),
            "\x1b[38;5;18m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Text), "\x1b[38;5;235m");
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingHigh),
            "\x1b[38;5;96m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingLow),
            "\x1b[38;5;67m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMax),
            "\x1b[38;5;125m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMedium),
            "\x1b[38;5;66m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMinimal),
            "\x1b[38;5;243m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingOff),
            "\x1b[38;5;145m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingText),
            "\x1b[38;5;242m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingXhigh),
            "\x1b[38;5;90m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffAdded),
            "\x1b[38;5;65m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffContext),
            "\x1b[38;5;242m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffRemoved),
            "\x1b[38;5;131m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolOutput),
            "\x1b[38;5;242m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolTitle),
            "\x1b[38;5;235m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::UserMessageText),
            "\x1b[38;5;235m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Warning), "\x1b[38;5;94m");
        assert_eq!(
            colors.background_sgr(Background::SelectedBg),
            "\x1b[48;5;188m"
        );
        assert_eq!(
            colors.background_sgr(Background::SearchMatchBg),
            "\x1b[48;5;188m"
        );
        assert_eq!(
            colors.background_sgr(Background::UserMessageBg),
            "\x1b[48;5;254m"
        );
        assert_eq!(
            colors.background_sgr(Background::CustomMessageBg),
            "\x1b[48;5;225m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolPendingBg),
            "\x1b[48;5;254m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolSuccessBg),
            "\x1b[48;5;255m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolErrorBg),
            "\x1b[48;5;255m"
        );
        compared += Foreground::COUNT + Background::COUNT;
    }
    {
        // custom / truecolor
        let colors = Colors::new(
            [
                Color::Rgb(Rgb::new(18, 52, 86)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(95, 135, 255)),
                Color::Rgb(Rgb::new(0, 215, 255)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(149, 117, 205)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(102, 102, 102)),
                Color::Rgb(Rgb::new(204, 102, 102)),
                Color::Indexed(17),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(240, 198, 116)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(129, 162, 190)),
                Color::Rgb(Rgb::new(102, 102, 102)),
                Color::Rgb(Rgb::new(138, 190, 183)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(106, 153, 85)),
                Color::Rgb(Rgb::new(220, 220, 170)),
                Color::Rgb(Rgb::new(86, 156, 214)),
                Color::Rgb(Rgb::new(181, 206, 168)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(206, 145, 120)),
                Color::Rgb(Rgb::new(78, 201, 176)),
                Color::Rgb(Rgb::new(156, 220, 254)),
                Color::Default,
                Color::Rgb(Rgb::new(178, 148, 187)),
                Color::Rgb(Rgb::new(95, 135, 175)),
                Color::Rgb(Rgb::new(255, 95, 255)),
                Color::Rgb(Rgb::new(129, 162, 190)),
                Color::Rgb(Rgb::new(110, 110, 110)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(209, 131, 232)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(204, 102, 102)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(255, 255, 0)),
            ],
            [
                Color::Indexed(42),
                Color::Rgb(Rgb::new(58, 58, 74)),
                Color::Rgb(Rgb::new(52, 53, 65)),
                Color::Rgb(Rgb::new(45, 40, 56)),
                Color::Default,
                Color::Rgb(Rgb::new(40, 50, 40)),
                Color::Rgb(Rgb::new(60, 40, 40)),
            ],
            ColorMode::TrueColor,
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Accent),
            "\x1b[38;2;18;52;86m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BashMode),
            "\x1b[38;2;181;189;104m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Border),
            "\x1b[38;2;95;135;255m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderAccent),
            "\x1b[38;2;0;215;255m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderMuted),
            "\x1b[38;2;80;80;80m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageLabel),
            "\x1b[38;2;149;117;205m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageText),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Dim),
            "\x1b[38;2;102;102;102m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Error),
            "\x1b[38;2;204;102;102m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::MdCode), "\x1b[38;5;17m");
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlock),
            "\x1b[38;2;181;189;104m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlockBorder),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdHeading),
            "\x1b[38;2;240;198;116m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdHr),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdLink),
            "\x1b[38;2;129;162;190m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdLinkUrl),
            "\x1b[38;2;102;102;102m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdListBullet),
            "\x1b[38;2;138;190;183m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdQuote),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdQuoteBorder),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Muted),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarThumb),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarTrack),
            "\x1b[38;2;80;80;80m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SearchMatchText),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Success),
            "\x1b[38;2;181;189;104m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxComment),
            "\x1b[38;2;106;153;85m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxFunction),
            "\x1b[38;2;220;220;170m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxKeyword),
            "\x1b[38;2;86;156;214m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxNumber),
            "\x1b[38;2;181;206;168m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxOperator),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxPunctuation),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxString),
            "\x1b[38;2;206;145;120m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxType),
            "\x1b[38;2;78;201;176m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxVariable),
            "\x1b[38;2;156;220;254m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Text), "\x1b[39m");
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingHigh),
            "\x1b[38;2;178;148;187m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingLow),
            "\x1b[38;2;95;135;175m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMax),
            "\x1b[38;2;255;95;255m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMedium),
            "\x1b[38;2;129;162;190m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMinimal),
            "\x1b[38;2;110;110;110m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingOff),
            "\x1b[38;2;80;80;80m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingText),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingXhigh),
            "\x1b[38;2;209;131;232m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffAdded),
            "\x1b[38;2;181;189;104m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffContext),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffRemoved),
            "\x1b[38;2;204;102;102m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolOutput),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolTitle),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::UserMessageText),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Warning),
            "\x1b[38;2;255;255;0m"
        );
        assert_eq!(
            colors.background_sgr(Background::SelectedBg),
            "\x1b[48;5;42m"
        );
        assert_eq!(
            colors.background_sgr(Background::SearchMatchBg),
            "\x1b[48;2;58;58;74m"
        );
        assert_eq!(
            colors.background_sgr(Background::UserMessageBg),
            "\x1b[48;2;52;53;65m"
        );
        assert_eq!(
            colors.background_sgr(Background::CustomMessageBg),
            "\x1b[48;2;45;40;56m"
        );
        assert_eq!(colors.background_sgr(Background::ToolPendingBg), "\x1b[49m");
        assert_eq!(
            colors.background_sgr(Background::ToolSuccessBg),
            "\x1b[48;2;40;50;40m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolErrorBg),
            "\x1b[48;2;60;40;40m"
        );
        compared += Foreground::COUNT + Background::COUNT;
    }
    {
        // custom / 256color
        let colors = Colors::new(
            [
                Color::Rgb(Rgb::new(18, 52, 86)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(95, 135, 255)),
                Color::Rgb(Rgb::new(0, 215, 255)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(149, 117, 205)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(102, 102, 102)),
                Color::Rgb(Rgb::new(204, 102, 102)),
                Color::Indexed(17),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(240, 198, 116)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(129, 162, 190)),
                Color::Rgb(Rgb::new(102, 102, 102)),
                Color::Rgb(Rgb::new(138, 190, 183)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(106, 153, 85)),
                Color::Rgb(Rgb::new(220, 220, 170)),
                Color::Rgb(Rgb::new(86, 156, 214)),
                Color::Rgb(Rgb::new(181, 206, 168)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(206, 145, 120)),
                Color::Rgb(Rgb::new(78, 201, 176)),
                Color::Rgb(Rgb::new(156, 220, 254)),
                Color::Default,
                Color::Rgb(Rgb::new(178, 148, 187)),
                Color::Rgb(Rgb::new(95, 135, 175)),
                Color::Rgb(Rgb::new(255, 95, 255)),
                Color::Rgb(Rgb::new(129, 162, 190)),
                Color::Rgb(Rgb::new(110, 110, 110)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(209, 131, 232)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(204, 102, 102)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(255, 255, 0)),
            ],
            [
                Color::Indexed(42),
                Color::Rgb(Rgb::new(58, 58, 74)),
                Color::Rgb(Rgb::new(52, 53, 65)),
                Color::Rgb(Rgb::new(45, 40, 56)),
                Color::Default,
                Color::Rgb(Rgb::new(40, 50, 40)),
                Color::Rgb(Rgb::new(60, 40, 40)),
            ],
            ColorMode::Ansi256,
        );
        assert_eq!(colors.foreground_sgr(Foreground::Accent), "\x1b[38;5;23m");
        assert_eq!(
            colors.foreground_sgr(Foreground::BashMode),
            "\x1b[38;5;143m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Border), "\x1b[38;5;69m");
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderAccent),
            "\x1b[38;5;45m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderMuted),
            "\x1b[38;5;239m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageLabel),
            "\x1b[38;5;104m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageText),
            "\x1b[38;5;188m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Dim), "\x1b[38;5;241m");
        assert_eq!(colors.foreground_sgr(Foreground::Error), "\x1b[38;5;167m");
        assert_eq!(colors.foreground_sgr(Foreground::MdCode), "\x1b[38;5;17m");
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlock),
            "\x1b[38;5;143m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlockBorder),
            "\x1b[38;5;244m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdHeading),
            "\x1b[38;5;222m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::MdHr), "\x1b[38;5;244m");
        assert_eq!(colors.foreground_sgr(Foreground::MdLink), "\x1b[38;5;109m");
        assert_eq!(
            colors.foreground_sgr(Foreground::MdLinkUrl),
            "\x1b[38;5;241m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdListBullet),
            "\x1b[38;5;109m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::MdQuote), "\x1b[38;5;244m");
        assert_eq!(
            colors.foreground_sgr(Foreground::MdQuoteBorder),
            "\x1b[38;5;244m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Muted), "\x1b[38;5;244m");
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarThumb),
            "\x1b[38;5;188m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarTrack),
            "\x1b[38;5;239m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SearchMatchText),
            "\x1b[38;5;188m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Success), "\x1b[38;5;143m");
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxComment),
            "\x1b[38;5;65m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxFunction),
            "\x1b[38;5;187m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxKeyword),
            "\x1b[38;5;74m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxNumber),
            "\x1b[38;5;151m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxOperator),
            "\x1b[38;5;188m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxPunctuation),
            "\x1b[38;5;188m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxString),
            "\x1b[38;5;174m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxType),
            "\x1b[38;5;79m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxVariable),
            "\x1b[38;5;153m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Text), "\x1b[39m");
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingHigh),
            "\x1b[38;5;139m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingLow),
            "\x1b[38;5;67m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMax),
            "\x1b[38;5;207m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMedium),
            "\x1b[38;5;109m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMinimal),
            "\x1b[38;5;242m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingOff),
            "\x1b[38;5;239m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingText),
            "\x1b[38;5;244m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingXhigh),
            "\x1b[38;5;176m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffAdded),
            "\x1b[38;5;143m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffContext),
            "\x1b[38;5;244m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffRemoved),
            "\x1b[38;5;167m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolOutput),
            "\x1b[38;5;244m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolTitle),
            "\x1b[38;5;188m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::UserMessageText),
            "\x1b[38;5;188m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Warning), "\x1b[38;5;226m");
        assert_eq!(
            colors.background_sgr(Background::SelectedBg),
            "\x1b[48;5;42m"
        );
        assert_eq!(
            colors.background_sgr(Background::SearchMatchBg),
            "\x1b[48;5;59m"
        );
        assert_eq!(
            colors.background_sgr(Background::UserMessageBg),
            "\x1b[48;5;59m"
        );
        assert_eq!(
            colors.background_sgr(Background::CustomMessageBg),
            "\x1b[48;5;17m"
        );
        assert_eq!(colors.background_sgr(Background::ToolPendingBg), "\x1b[49m");
        assert_eq!(
            colors.background_sgr(Background::ToolSuccessBg),
            "\x1b[48;5;22m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolErrorBg),
            "\x1b[48;5;52m"
        );
        compared += Foreground::COUNT + Background::COUNT;
    }
    {
        // fallbacks / truecolor
        let colors = Colors::new(
            [
                Color::Rgb(Rgb::new(18, 52, 86)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(95, 135, 255)),
                Color::Rgb(Rgb::new(0, 215, 255)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(149, 117, 205)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(102, 102, 102)),
                Color::Rgb(Rgb::new(204, 102, 102)),
                Color::Indexed(17),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(240, 198, 116)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(129, 162, 190)),
                Color::Rgb(Rgb::new(102, 102, 102)),
                Color::Rgb(Rgb::new(138, 190, 183)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Default,
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Default,
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(106, 153, 85)),
                Color::Rgb(Rgb::new(220, 220, 170)),
                Color::Rgb(Rgb::new(86, 156, 214)),
                Color::Rgb(Rgb::new(181, 206, 168)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(206, 145, 120)),
                Color::Rgb(Rgb::new(78, 201, 176)),
                Color::Rgb(Rgb::new(156, 220, 254)),
                Color::Default,
                Color::Rgb(Rgb::new(178, 148, 187)),
                Color::Rgb(Rgb::new(95, 135, 175)),
                Color::Rgb(Rgb::new(209, 131, 232)),
                Color::Rgb(Rgb::new(129, 162, 190)),
                Color::Rgb(Rgb::new(110, 110, 110)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(209, 131, 232)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(204, 102, 102)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(255, 255, 0)),
            ],
            [
                Color::Indexed(42),
                Color::Indexed(42),
                Color::Rgb(Rgb::new(52, 53, 65)),
                Color::Rgb(Rgb::new(45, 40, 56)),
                Color::Default,
                Color::Rgb(Rgb::new(40, 50, 40)),
                Color::Rgb(Rgb::new(60, 40, 40)),
            ],
            ColorMode::TrueColor,
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Accent),
            "\x1b[38;2;18;52;86m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BashMode),
            "\x1b[38;2;181;189;104m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Border),
            "\x1b[38;2;95;135;255m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderAccent),
            "\x1b[38;2;0;215;255m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderMuted),
            "\x1b[38;2;80;80;80m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageLabel),
            "\x1b[38;2;149;117;205m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageText),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Dim),
            "\x1b[38;2;102;102;102m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Error),
            "\x1b[38;2;204;102;102m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::MdCode), "\x1b[38;5;17m");
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlock),
            "\x1b[38;2;181;189;104m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlockBorder),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdHeading),
            "\x1b[38;2;240;198;116m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdHr),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdLink),
            "\x1b[38;2;129;162;190m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdLinkUrl),
            "\x1b[38;2;102;102;102m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdListBullet),
            "\x1b[38;2;138;190;183m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdQuote),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdQuoteBorder),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Muted),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarThumb),
            "\x1b[39m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarTrack),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SearchMatchText),
            "\x1b[39m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Success),
            "\x1b[38;2;181;189;104m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxComment),
            "\x1b[38;2;106;153;85m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxFunction),
            "\x1b[38;2;220;220;170m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxKeyword),
            "\x1b[38;2;86;156;214m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxNumber),
            "\x1b[38;2;181;206;168m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxOperator),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxPunctuation),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxString),
            "\x1b[38;2;206;145;120m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxType),
            "\x1b[38;2;78;201;176m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxVariable),
            "\x1b[38;2;156;220;254m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Text), "\x1b[39m");
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingHigh),
            "\x1b[38;2;178;148;187m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingLow),
            "\x1b[38;2;95;135;175m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMax),
            "\x1b[38;2;209;131;232m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMedium),
            "\x1b[38;2;129;162;190m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMinimal),
            "\x1b[38;2;110;110;110m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingOff),
            "\x1b[38;2;80;80;80m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingText),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingXhigh),
            "\x1b[38;2;209;131;232m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffAdded),
            "\x1b[38;2;181;189;104m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffContext),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffRemoved),
            "\x1b[38;2;204;102;102m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolOutput),
            "\x1b[38;2;128;128;128m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolTitle),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::UserMessageText),
            "\x1b[38;2;212;212;212m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::Warning),
            "\x1b[38;2;255;255;0m"
        );
        assert_eq!(
            colors.background_sgr(Background::SelectedBg),
            "\x1b[48;5;42m"
        );
        assert_eq!(
            colors.background_sgr(Background::SearchMatchBg),
            "\x1b[48;5;42m"
        );
        assert_eq!(
            colors.background_sgr(Background::UserMessageBg),
            "\x1b[48;2;52;53;65m"
        );
        assert_eq!(
            colors.background_sgr(Background::CustomMessageBg),
            "\x1b[48;2;45;40;56m"
        );
        assert_eq!(colors.background_sgr(Background::ToolPendingBg), "\x1b[49m");
        assert_eq!(
            colors.background_sgr(Background::ToolSuccessBg),
            "\x1b[48;2;40;50;40m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolErrorBg),
            "\x1b[48;2;60;40;40m"
        );
        compared += Foreground::COUNT + Background::COUNT;
    }
    {
        // fallbacks / 256color
        let colors = Colors::new(
            [
                Color::Rgb(Rgb::new(18, 52, 86)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(95, 135, 255)),
                Color::Rgb(Rgb::new(0, 215, 255)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(149, 117, 205)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(102, 102, 102)),
                Color::Rgb(Rgb::new(204, 102, 102)),
                Color::Indexed(17),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(240, 198, 116)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(129, 162, 190)),
                Color::Rgb(Rgb::new(102, 102, 102)),
                Color::Rgb(Rgb::new(138, 190, 183)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Default,
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Default,
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(106, 153, 85)),
                Color::Rgb(Rgb::new(220, 220, 170)),
                Color::Rgb(Rgb::new(86, 156, 214)),
                Color::Rgb(Rgb::new(181, 206, 168)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(206, 145, 120)),
                Color::Rgb(Rgb::new(78, 201, 176)),
                Color::Rgb(Rgb::new(156, 220, 254)),
                Color::Default,
                Color::Rgb(Rgb::new(178, 148, 187)),
                Color::Rgb(Rgb::new(95, 135, 175)),
                Color::Rgb(Rgb::new(209, 131, 232)),
                Color::Rgb(Rgb::new(129, 162, 190)),
                Color::Rgb(Rgb::new(110, 110, 110)),
                Color::Rgb(Rgb::new(80, 80, 80)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(209, 131, 232)),
                Color::Rgb(Rgb::new(181, 189, 104)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(204, 102, 102)),
                Color::Rgb(Rgb::new(128, 128, 128)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(212, 212, 212)),
                Color::Rgb(Rgb::new(255, 255, 0)),
            ],
            [
                Color::Indexed(42),
                Color::Indexed(42),
                Color::Rgb(Rgb::new(52, 53, 65)),
                Color::Rgb(Rgb::new(45, 40, 56)),
                Color::Default,
                Color::Rgb(Rgb::new(40, 50, 40)),
                Color::Rgb(Rgb::new(60, 40, 40)),
            ],
            ColorMode::Ansi256,
        );
        assert_eq!(colors.foreground_sgr(Foreground::Accent), "\x1b[38;5;23m");
        assert_eq!(
            colors.foreground_sgr(Foreground::BashMode),
            "\x1b[38;5;143m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Border), "\x1b[38;5;69m");
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderAccent),
            "\x1b[38;5;45m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::BorderMuted),
            "\x1b[38;5;239m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageLabel),
            "\x1b[38;5;104m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::CustomMessageText),
            "\x1b[38;5;188m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Dim), "\x1b[38;5;241m");
        assert_eq!(colors.foreground_sgr(Foreground::Error), "\x1b[38;5;167m");
        assert_eq!(colors.foreground_sgr(Foreground::MdCode), "\x1b[38;5;17m");
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlock),
            "\x1b[38;5;143m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdCodeBlockBorder),
            "\x1b[38;5;244m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdHeading),
            "\x1b[38;5;222m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::MdHr), "\x1b[38;5;244m");
        assert_eq!(colors.foreground_sgr(Foreground::MdLink), "\x1b[38;5;109m");
        assert_eq!(
            colors.foreground_sgr(Foreground::MdLinkUrl),
            "\x1b[38;5;241m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::MdListBullet),
            "\x1b[38;5;109m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::MdQuote), "\x1b[38;5;244m");
        assert_eq!(
            colors.foreground_sgr(Foreground::MdQuoteBorder),
            "\x1b[38;5;244m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Muted), "\x1b[38;5;244m");
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarThumb),
            "\x1b[39m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ScrollbarTrack),
            "\x1b[38;5;244m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SearchMatchText),
            "\x1b[39m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Success), "\x1b[38;5;143m");
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxComment),
            "\x1b[38;5;65m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxFunction),
            "\x1b[38;5;187m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxKeyword),
            "\x1b[38;5;74m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxNumber),
            "\x1b[38;5;151m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxOperator),
            "\x1b[38;5;188m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxPunctuation),
            "\x1b[38;5;188m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxString),
            "\x1b[38;5;174m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxType),
            "\x1b[38;5;79m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::SyntaxVariable),
            "\x1b[38;5;153m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Text), "\x1b[39m");
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingHigh),
            "\x1b[38;5;139m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingLow),
            "\x1b[38;5;67m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMax),
            "\x1b[38;5;176m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMedium),
            "\x1b[38;5;109m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingMinimal),
            "\x1b[38;5;242m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingOff),
            "\x1b[38;5;239m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingText),
            "\x1b[38;5;244m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ThinkingXhigh),
            "\x1b[38;5;176m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffAdded),
            "\x1b[38;5;143m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffContext),
            "\x1b[38;5;244m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolDiffRemoved),
            "\x1b[38;5;167m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolOutput),
            "\x1b[38;5;244m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::ToolTitle),
            "\x1b[38;5;188m"
        );
        assert_eq!(
            colors.foreground_sgr(Foreground::UserMessageText),
            "\x1b[38;5;188m"
        );
        assert_eq!(colors.foreground_sgr(Foreground::Warning), "\x1b[38;5;226m");
        assert_eq!(
            colors.background_sgr(Background::SelectedBg),
            "\x1b[48;5;42m"
        );
        assert_eq!(
            colors.background_sgr(Background::SearchMatchBg),
            "\x1b[48;5;42m"
        );
        assert_eq!(
            colors.background_sgr(Background::UserMessageBg),
            "\x1b[48;5;59m"
        );
        assert_eq!(
            colors.background_sgr(Background::CustomMessageBg),
            "\x1b[48;5;17m"
        );
        assert_eq!(colors.background_sgr(Background::ToolPendingBg), "\x1b[49m");
        assert_eq!(
            colors.background_sgr(Background::ToolSuccessBg),
            "\x1b[48;5;22m"
        );
        assert_eq!(
            colors.background_sgr(Background::ToolErrorBg),
            "\x1b[48;5;52m"
        );
        compared += Foreground::COUNT + Background::COUNT;
    }
    assert_eq!(compared, 448);
}
