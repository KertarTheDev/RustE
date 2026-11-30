use unicode_width::UnicodeWidthStr;

fn assert_one(value: &str) {
    assert_eq!(value.width(), 1, "{value:?}");
}

#[test]
fn arabic_mixed_variation_selector_pairs_preserve_ligatures() {
    for lam in ['\u{644}', '\u{6b8}'] {
        for alef in ['\u{627}', '\u{623}'] {
            for first in '\u{fe00}'..='\u{fe0f}' {
                for second in '\u{fe00}'..='\u{fe0f}' {
                    assert_one(&format!("{lam}{first}{second}{alef}"));
                }
            }
        }
    }
}

#[test]
fn arabic_three_selectors_preserve_ligatures() {
    for first in '\u{fe00}'..='\u{fe0f}' {
        for second in '\u{fe00}'..='\u{fe0f}' {
            for third in '\u{fe00}'..='\u{fe0f}' {
                assert_one(&format!("\u{644}{first}{second}{third}\u{627}"));
            }
        }
    }
}

#[test]
fn non_arabic_ligature_controls_preserve_transparent_selectors() {
    for first in ['\u{fe01}', '\u{fe0e}', '\u{fe0f}'] {
        for second in ['\u{fe01}', '\u{fe0e}', '\u{fe0f}'] {
            assert_one(&format!("\u{5d0}{first}\u{200d}{second}\u{5dc}"));
            assert_one(&format!("\u{1a15}{first}\u{1a17}\u{200d}{second}\u{1a10}"));
            assert_one(&format!("\u{a4f8}{first}{second}\u{a4fc}"));
        }
    }
}

#[test]
fn editor_vertical_column_uses_the_preserved_ligature_width() {
    use local_agent_terminal::editor::{Editor, Key};

    for source in [
        "xy\n\u{644}\u{fe01}\u{fe0e}\u{627}",
        "xy\n\u{644}\u{fe0e}\u{fe01}\u{627}",
    ] {
        let mut editor = Editor::default();
        editor.set(source.into());
        editor.edit(Key::Up);
        assert_eq!(editor.cursor, 1);
        assert_eq!(editor.text, source);
    }
}
