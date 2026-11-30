use super::*;
use crate::{Background, Color, ColorMode, Colors, Palette, Rgb};
use unicode_width::UnicodeWidthStr;

struct ReferenceLine {
    text: &'static str,
    kind: Kind,
    changes: &'static [(usize, usize)],
}
struct Reference {
    name: &'static str,
    source: &'static str,
    lines: &'static [ReferenceLine],
}
include!("../../tests/fixtures/pi_numbered_diff_cases.rs");
include!("../../tests/fixtures/pi_numbered_diff_supplement.rs");

fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            assert_eq!(chars.next(), Some('['));
            for c in chars.by_ref() {
                if c == 'm' {
                    break;
                }
                assert!(c.is_ascii_digit() || c == ';');
            }
        } else {
            out.push(c);
        }
    }
    out
}
#[test]
fn actual_original_numbered_rows_and_word_changes_match_the_frozen_reference() {
    assert_eq!(REFERENCE.len(), 21);
    for case in REFERENCE {
        let diff = Diff::parse(case.source).unwrap_or_else(|e| panic!("{}: {e}", case.name));
        assert_eq!(diff.lines.len(), case.lines.len(), "{}", case.name);
        for (row, expected) in diff.lines.iter().zip(case.lines) {
            assert_eq!(row.text, editor::safe(expected.text), "{}", case.name);
            assert_eq!(row.kind, expected.kind, "{}", case.name);
            let changes = expected
                .changes
                .iter()
                .map(|&(a, b)| a..b)
                .collect::<Vec<_>>();
            assert_eq!(row.changes, changes, "{} {:?}", case.name, row.text);
        }
    }
}

#[test]
fn supplemental_original_whitespace_unicode_and_repetition_keep_projected_glyph_changes() {
    assert_eq!(SUPPLEMENT.len(), 971);
    for case in SUPPLEMENT {
        let diff = Diff::parse(case.source).unwrap_or_else(|e| panic!("{}: {e}", case.name));
        assert_eq!(diff.lines.len(), case.lines.len(), "{}", case.name);
        for (row, expected) in diff.lines.iter().zip(case.lines) {
            assert_eq!(row.text, expected.text, "{}", case.name);
            assert_eq!(row.kind, expected.kind, "{}", case.name);
            for (at, glyph) in row.text.grapheme_indices(true) {
                let original = expected
                    .changes
                    .iter()
                    .any(|&(a, b)| a < at + glyph.len() && b > at);
                let native = row
                    .changes
                    .iter()
                    .any(|range| range.start <= at && range.end >= at + glyph.len());
                assert_eq!(native, original, "{} {:?} {at}", case.name, row.text);
            }
            let boundaries = row
                .text
                .grapheme_indices(true)
                .map(|(at, _)| at)
                .chain(std::iter::once(row.text.len()))
                .collect::<Vec<_>>();
            assert!(
                row.changes
                    .iter()
                    .all(|range| boundaries.contains(&range.start)
                        && boundaries.contains(&range.end))
            );
        }
    }
}
#[test]
fn semantic_slots_and_legacy_palettes_keep_every_plain_wrapped_row() {
    let fg = std::array::from_fn(|i| Color::Indexed((80 + i) as u8));
    let theme = Theme::colors(Colors::new(
        fg,
        [Color::Default; Background::COUNT],
        ColorMode::TrueColor,
    ));
    let source = " 1 keep 界\n-2 old e\u{301}\n+2 new e\u{301}";
    let diff = Diff::parse(source).unwrap();
    let literal = diff
        .lines()
        .iter()
        .map(|line| line.text())
        .collect::<Vec<_>>();
    for theme in [
        theme,
        Theme::Terminal,
        Theme::Dark,
        Theme::Light,
        Theme::custom(Palette::new(
            Rgb::new(1, 2, 3),
            Rgb::new(4, 5, 6),
            SyntaxColors::DARK,
        )),
    ] {
        for width in 1..=80 {
            let expected = literal
                .iter()
                .flat_map(|line| editor::wrap(line, width))
                .collect::<Vec<_>>();
            assert_eq!(diff.render(width, false, &theme), expected);
            let colored = diff.render(width, true, &theme);
            assert_eq!(
                colored.iter().map(|line| plain(line)).collect::<Vec<_>>(),
                expected
            );
            assert!(expected.iter().all(|line| line.width() <= width));
        }
        if let Theme::Colors(colors) = &theme {
            let out = diff.render(90, true, &theme).join("\n");
            for slot in [
                Foreground::ToolDiffContext,
                Foreground::ToolDiffRemoved,
                Foreground::ToolDiffAdded,
            ] {
                assert!(out.contains(colors.foreground_sgr(slot)));
            }
            assert!(out.contains("\x1b[7m"));
        }
    }
}
#[test]
fn emphasis_keeps_whole_graphemes_and_terminal_controls_remain_literal() {
    let diff = Diff::parse("-1 e\u{301}\n+1 e\u{300}").unwrap();
    for row in &diff.lines {
        assert_eq!(row.changes.len(), 1);
        assert_eq!(row.changes[0], 3..6);
    }
    let diff = Diff::parse("-1 old\x1b[31m\u{202e}\n+1 new\x1b[2J\u{2066}").unwrap();
    for row in diff.lines() {
        assert!(!row.text.contains('\x1b'));
        assert!(!row.text.contains('\u{202e}'));
    }
    let out = diff.render(80, false, &Theme::Terminal).join("\n");
    assert!(out.contains("\\u{1b}[31m") && out.contains("\\u{202e}") && out.contains("\\u{2066}"));
    assert!(!out.contains('\x1b'));
}
#[test]
fn limits_refuse_whole_inputs_instead_of_truncating_or_returning_partial_diff() {
    assert_eq!(Diff::parse(&"x".repeat(32 * 1024 + 1)), Err(Limit::Input));
    assert_eq!(Diff::parse(&"\n".repeat(256)), Err(Limit::Lines));
    let words = "a! ".repeat(257);
    assert_eq!(
        Diff::parse(&format!("-1 {words}\n+1 replacement")),
        Err(Limit::Words)
    );
    let old = (0..256)
        .map(|i| format!("alpha{i}"))
        .collect::<Vec<_>>()
        .join(" ");
    let new = (0..256)
        .map(|i| format!("beta{i}"))
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(
        Diff::parse(&format!("-1 {old}\n+1 {new}")),
        Err(Limit::Work)
    );
    assert_eq!(
        Diff::parse("+1 valid").unwrap().lines()[0].text(),
        "+1 valid"
    );
}
#[test]
fn immutable_snapshots_remain_send_sync_and_repeated_rendering_does_not_change_spans() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<Diff>();
    let diff = Diff::parse("-1 first old last\n+1 first new last").unwrap();
    let saved = diff.clone();
    for width in [0, 1, 12, 80, usize::MAX] {
        let _ = diff.render(width, true, &Theme::Terminal);
        assert_eq!(diff, saved);
    }
}
