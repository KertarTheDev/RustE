//! Public line editing must retain original separator bytes and whole graphemes.
use local_agent_terminal::editor::{Editor, Key};
use unicode_segmentation::UnicodeSegmentation;

fn boundary(editor: &Editor) {
    assert!(
        editor.cursor == editor.text.len()
            || editor
                .text
                .grapheme_indices(true)
                .any(|(index, _)| index == editor.cursor),
        "cursor {} splits {:?}",
        editor.cursor,
        editor.text,
    );
}

#[test]
fn home_end_and_vertical_navigation_preserve_crlf_boundaries() {
    let original = "ab\r\ncdef\r\n界e\u{301}";
    let mut editor = Editor::default();
    editor.set(original.into());
    for (key, expected) in [
        (Key::Home, 10),
        (Key::Up, 4),
        (Key::End, 8),
        (Key::Down, 16),
        (Key::Home, 10),
        (Key::Up, 4),
        (Key::Up, 0),
        (Key::End, 2),
        (Key::Down, 6),
        (Key::Down, 13),
    ] {
        editor.edit(key);
        assert_eq!(editor.cursor, expected);
        assert_eq!(editor.text, original);
        boundary(&editor);
    }
    editor.set("ab\r\ncdef".into());
    editor.edit(Key::Up);
    assert_eq!(editor.cursor, 2);
    editor.edit(Key::Down);
    assert_eq!(editor.cursor, 6);
    boundary(&editor);
}

#[test]
fn kill_end_preserves_the_complete_separator_and_undo_redo() {
    let original = "ab\r\ncdef";
    let mut editor = Editor::default();
    editor.set(original.into());
    editor.cursor = 1;
    editor.edit(Key::KillEnd);
    assert_eq!(editor.text, "a\r\ncdef");
    assert_eq!(editor.cursor, 1);
    editor.edit(Key::Undo);
    assert_eq!(editor.text, original);
    assert_eq!(editor.cursor, 1);
    editor.edit(Key::Redo);
    assert_eq!(editor.text, "a\r\ncdef");
    assert_eq!(editor.cursor, 1);
    boundary(&editor);

    editor.set("ab\r\n".into());
    editor.cursor = 0;
    editor.edit(Key::KillEnd);
    assert_eq!(editor.text, "\r\n");
    editor.edit(Key::KillEnd);
    assert_eq!(editor.text, "\r\n");
    editor.edit(Key::Undo);
    assert_eq!(editor.text, "ab\r\n");
}

#[test]
fn deletion_and_history_preserve_whole_original_line_breaks() {
    let original = "ab\r\ncdef";
    for (key, cursor) in [(Key::Delete, 2), (Key::Backspace, 4)] {
        let mut editor = Editor::default();
        editor.set(original.into());
        editor.cursor = cursor;
        editor.edit(key);
        assert_eq!(editor.text, "abcdef");
        assert_eq!(editor.cursor, 2);
        editor.edit(Key::Undo);
        assert_eq!(editor.text, original);
        assert_eq!(editor.cursor, cursor);
        editor.edit(Key::Redo);
        assert_eq!(editor.text, "abcdef");
        boundary(&editor);
    }

    let mut editor = Editor::default();
    editor.history = vec![original.into()];
    editor.set("unsent e\u{301}".into());
    editor.edit(Key::Up);
    assert_eq!(editor.text, original);
    editor.edit(Key::End);
    editor.edit(Key::Down);
    assert_eq!(editor.text, "unsent e\u{301}");
    assert_eq!(editor.history, [original]);
    boundary(&editor);
}

#[test]
fn mixed_endings_and_unicode_remain_at_grapheme_boundaries_after_line_edits() {
    let cases: &[&[&str]] = &[
        &["a", "b", "\r\n", "c", "d", "\n", "界", "e\u{301}"],
        &["\r\n", "\r\n", "x", "\r\n"],
        &["e\u{301}", " ", "👩‍💻", "\n", "\u{0600}a", "\r\n"],
        &["a", "\r", "b", "\n", "c"],
        &[],
    ];
    for &clusters in cases {
        let original = clusters.concat();
        assert_eq!(original.graphemes(true).collect::<Vec<_>>(), clusters);
        let mut cursor = 0;
        for cluster in clusters.iter().chain(std::iter::once(&"")) {
            for key in [
                Key::Left,
                Key::Right,
                Key::Home,
                Key::End,
                Key::Up,
                Key::Down,
                Key::KillStart,
                Key::KillEnd,
                Key::Delete,
                Key::Backspace,
            ] {
                let mut editor = Editor::default();
                editor.set(original.clone());
                editor.cursor = cursor;
                editor.edit(key);
                boundary(&editor);
                editor.edit(Key::Undo);
                boundary(&editor);
                editor.edit(Key::Redo);
                boundary(&editor);
            }
            cursor += cluster.len();
        }
    }
}
