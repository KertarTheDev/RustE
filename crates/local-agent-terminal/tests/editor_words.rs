//! Word actions preserve complete extended graphemes and exact restored bytes.
use local_agent_terminal::editor::{Editor, Key};
use std::collections::BTreeSet;
use unicode_segmentation::UnicodeSegmentation;

fn boundary(editor: &Editor) {
    assert!(
        editor.cursor == editor.text.len()
            || editor
                .text
                .grapheme_indices(true)
                .any(|(i, _)| i == editor.cursor),
        "cursor {} splits {:?}",
        editor.cursor,
        editor.text
    );
}

#[test]
fn word_right_crosses_complete_prepend_space_and_symbol_graphemes() {
    for tail in [" ", "😀", "🇦"] {
        let original = format!("\n\u{0600}{tail}");
        for cursor in [0, 1] {
            let mut editor = Editor::default();
            editor.set(original.clone());
            editor.cursor = cursor;
            editor.edit(Key::WordRight);
            assert_eq!(editor.text, original);
            assert_eq!(editor.cursor, original.len());
            boundary(&editor);
        }
    }
}

#[test]
fn word_left_stops_before_complete_prepend_symbol_graphemes() {
    for tail in ["😀", "🇦", "🇧"] {
        let original = format!("\n\u{0600}{tail}");
        let mut editor = Editor::default();
        editor.set(original.clone());
        editor.edit(Key::WordLeft);
        assert_eq!(editor.text, original);
        assert_eq!(editor.cursor, 1);
        boundary(&editor);
    }
}

#[test]
fn word_deletion_preserves_complete_clusters_and_exact_undo_redo() {
    for tail in ["😀", "🇦", "🇧"] {
        let prefix = format!("\n\u{0600}{tail}");
        let original = format!("{prefix} suffix");
        let mut editor = Editor::default();
        editor.set(original.clone());
        editor.cursor = prefix.len();
        editor.edit(Key::KillWord);
        assert_eq!(editor.text, "\n suffix");
        assert_eq!(editor.cursor, 1);
        boundary(&editor);
        editor.edit(Key::Undo);
        assert_eq!(editor.text, original);
        assert_eq!(editor.cursor, prefix.len());
        boundary(&editor);
        editor.edit(Key::Redo);
        assert_eq!(editor.text, "\n suffix");
        assert_eq!(editor.cursor, 1);
        boundary(&editor);
    }
}

#[test]
fn ordinary_words_letters_and_unchanged_drafts_keep_their_existing_behavior() {
    for original in ["one two", "x \u{0600}a", "x e\u{301}", "x 👩‍💻"] {
        let mut editor = Editor::default();
        editor.set(original.into());
        let first_space = original.find(' ').unwrap();
        editor.edit(Key::WordLeft);
        assert_eq!(editor.cursor, first_space + 1);
        assert_eq!(editor.text, original);
        boundary(&editor);
        editor.edit(Key::WordRight);
        assert_eq!(editor.cursor, original.len());
        assert_eq!(editor.text, original);
        boundary(&editor);
        editor.edit(Key::KillWord);
        assert_eq!(editor.text, original[..first_space + 1]);
        boundary(&editor);
        editor.edit(Key::Undo);
        assert_eq!(editor.text, original);
        editor.edit(Key::Redo);
        boundary(&editor);
    }
}

#[test]
fn finite_mixed_unicode_word_actions_never_split_original_clusters() {
    let atoms = [
        "", "a", " ", "\n", "\r\n", "\u{0600}", "😀", "\u{0301}", "\u{200d}", "🇦", "🇧", "\u{0903}",
        "क्", "ष",
    ];
    let mut corpus = BTreeSet::new();
    for a in atoms {
        for b in atoms {
            for c in atoms {
                corpus.insert(format!("{a}{b}{c}"));
            }
        }
    }
    assert_eq!(corpus.len(), 2380);
    let mut actions = 0;
    for text in corpus {
        let positions: Vec<_> = text
            .grapheme_indices(true)
            .map(|(i, _)| i)
            .chain(std::iter::once(text.len()))
            .collect();
        for &cursor in &positions {
            for key in [Key::WordLeft, Key::WordRight, Key::KillWord] {
                let is_deletion = key == Key::KillWord;
                let mut editor = Editor::default();
                editor.set(text.clone());
                editor.cursor = cursor;
                editor.edit(key);
                boundary(&editor);
                actions += 1;
                if is_deletion {
                    let suffix = &text[cursor..];
                    assert!(editor.text.ends_with(suffix));
                    let start = editor.text.len() - suffix.len();
                    assert_eq!(&editor.text[..start], &text[..start]);
                    assert!(positions.contains(&start), "partial deletion in {text:?}");
                    editor.edit(Key::Undo);
                    assert_eq!(editor.text, text);
                    assert_eq!(editor.cursor, cursor);
                    boundary(&editor);
                    editor.edit(Key::Redo);
                    boundary(&editor);
                } else {
                    assert_eq!(editor.text, text);
                }
            }
        }
    }
    assert_eq!(actions, 24168);
}
