//! Public host refreshes must not invalidate private navigation indices.
use local_agent_terminal::editor::{Editor, Key};
use unicode_segmentation::UnicodeSegmentation;

const DRAFT: &str = "unsent e\u{301} 👩‍💻 界 draft";

#[test]
fn history_draft_cursor_restores_before_the_next_edit() {
    for draft in [DRAFT, "e\u{301}👩‍💻界\nsecond line", "界\r\nsecond line"] {
        let first_line = draft.find(['\r', '\n']).unwrap_or(draft.len());
        for cursor in draft
            .grapheme_indices(true)
            .map(|(index, _)| index)
            .chain([draft.len()])
            .filter(|index| *index <= first_line)
        {
            let mut editor = Editor::default();
            editor.history = vec!["previous prompt".into()];
            editor.set(draft.into());
            editor.cursor = cursor;
            editor.edit(Key::Up);
            assert_eq!(editor.text, "previous prompt");
            editor.edit(Key::Down);
            assert_eq!((editor.text.as_str(), editor.cursor), (draft, cursor));
            editor.insert("X");
            assert_eq!(
                editor.text,
                format!("{}X{}", &draft[..cursor], &draft[cursor..])
            );
            editor.edit(Key::Undo);
            assert_eq!((editor.text.as_str(), editor.cursor), (draft, cursor));
        }
    }
}

#[test]
fn dedicated_history_actions_ignore_line_position_and_restore_every_grapheme_cursor() {
    for draft in [DRAFT, "e\u{301}👩‍💻界\nsecond line", "first\r\n界👩‍💻"] {
        for cursor in draft
            .grapheme_indices(true)
            .map(|(index, _)| index)
            .chain([draft.len()])
        {
            let mut editor = Editor::default();
            editor.history = vec!["old\nmultiline".into(), "new\r\nmultiline".into()];
            editor.set(draft.into());
            editor.cursor = cursor;
            editor.edit(Key::HistoryNext);
            assert_eq!((editor.text.as_str(), editor.cursor), (draft, cursor));
            editor.edit(Key::HistoryPrevious);
            assert_eq!(editor.text, "new\r\nmultiline");
            editor.edit(Key::HistoryPrevious);
            editor.edit(Key::HistoryPrevious);
            assert_eq!(editor.text, "old\nmultiline");
            editor.edit(Key::HistoryNext);
            assert_eq!(editor.text, "new\r\nmultiline");
            editor.edit(Key::HistoryNext);
            assert_eq!((editor.text.as_str(), editor.cursor), (draft, cursor));
            editor.insert("X");
            let edited = editor.text.clone();
            editor.edit(Key::Undo);
            assert_eq!((editor.text.as_str(), editor.cursor), (draft, cursor));
            editor.edit(Key::Redo);
            assert_eq!(editor.text, edited);
            assert_eq!(editor.submit(), edited);
            editor.edit(Key::HistoryPrevious);
            editor.edit(Key::HistoryNext);
            assert_eq!((editor.text.as_str(), editor.cursor), ("", 0));
        }
    }
}

#[test]
fn dedicated_history_refresh_retains_the_saved_cursor_and_original_history_bytes() {
    let mut editor = Editor::default();
    editor.history = vec!["first".into(), "second".into(), "third".into()];
    editor.set("first line\n界👩‍💻 draft".into());
    editor.cursor = "first line\n界".len();
    let saved = (editor.text.clone(), editor.cursor);
    editor.edit(Key::HistoryPrevious);
    editor.history.clear();
    editor.edit(Key::HistoryPrevious);
    editor.edit(Key::HistoryNext);
    assert_eq!(editor.text, "third");
    editor.history.push("replacement\r\nunchanged".into());
    editor.edit(Key::HistoryPrevious);
    assert_eq!(editor.text, "replacement\r\nunchanged");
    editor.edit(Key::HistoryNext);
    assert_eq!((editor.text.clone(), editor.cursor), saved);
    assert_eq!(editor.history, ["replacement\r\nunchanged"]);
}

fn selected() -> Editor {
    let mut editor = Editor::default();
    editor.history = vec!["first".into(), "second".into(), "third".into()];
    editor.insert(DRAFT);
    editor.edit(Key::Up);
    assert_eq!(editor.text, "third");
    editor
}

fn text(editor: &Editor, expected: &str) {
    assert_eq!(editor.text, expected);
    assert_eq!(editor.cursor, expected.len());
}

#[test]
fn truncating_selected_history_retains_the_unsent_draft_and_undo_redo() {
    let mut editor = selected();
    editor.history.truncate(1);
    editor.edit(Key::Up);
    text(&editor, "first");
    editor.edit(Key::Down);
    text(&editor, DRAFT);
    editor.edit(Key::Undo);
    text(&editor, "");
    editor.edit(Key::Redo);
    text(&editor, DRAFT);
    assert_eq!(editor.history, ["first"]);
}

#[test]
fn replacing_selected_history_navigates_the_new_list_then_restores_the_draft() {
    let mut editor = selected();
    editor.history = vec!["новая e\u{301}".into(), "界 👩‍💻".into()];
    editor.edit(Key::Up);
    text(&editor, "界 👩‍💻");
    editor.edit(Key::Up);
    text(&editor, "новая e\u{301}");
    editor.edit(Key::Up);
    text(&editor, "новая e\u{301}");
    editor.edit(Key::Down);
    text(&editor, "界 👩‍💻");
    editor.edit(Key::Down);
    text(&editor, DRAFT);
}

#[test]
fn empty_then_refilled_history_keeps_current_text_and_the_pending_draft() {
    let mut editor = selected();
    editor.history.clear();
    editor.edit(Key::Up);
    editor.edit(Key::Down);
    text(&editor, "third");
    editor.history.push("replacement".into());
    editor.edit(Key::Up);
    text(&editor, "replacement");
    editor.edit(Key::Down);
    text(&editor, DRAFT);
}

#[test]
fn stable_and_extended_history_keep_navigation_and_submission_order() {
    let mut editor = selected();
    editor.edit(Key::Up);
    text(&editor, "second");
    editor.history.push("fourth".into());
    for expected in ["third", "fourth", DRAFT] {
        editor.edit(Key::Down);
        text(&editor, expected);
    }
    editor.edit(Key::Left);
    editor.edit(Key::Backspace);
    let edited = editor.text.clone();
    assert_ne!(edited, DRAFT);
    editor.edit(Key::Undo);
    assert_eq!(editor.text, DRAFT);
    assert_eq!(editor.cursor, DRAFT.len() - 1);
    assert_eq!(editor.submit(), DRAFT);
    text(&editor, "");
    assert_eq!(
        editor.history,
        ["first", "second", "third", "fourth", DRAFT]
    );
    editor.edit(Key::Up);
    text(&editor, DRAFT);
}
