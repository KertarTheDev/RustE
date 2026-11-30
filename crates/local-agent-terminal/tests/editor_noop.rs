//! Empty frontend input must leave both undo and redo available.
use local_agent_terminal::editor::{Editor, Input, Key};

fn empty_input(editor: &mut Editor, route: usize) {
    match route {
        0 => editor.insert(""),
        1 => editor.edit(Key::Text(String::new())),
        2 => editor.edit(Key::Paste(String::new())),
        3 => {
            let mut input = Input::default();
            let mut keys = Vec::new();
            for byte in b"\x1b[200~\x1b[201~" {
                keys.extend(input.feed(&[*byte]));
            }
            assert_eq!(keys, [Key::Paste(String::new())]);
            for key in keys {
                editor.edit(key);
            }
        }
        _ => unreachable!(),
    }
}

#[test]
fn empty_input_keeps_the_last_real_edit_as_one_undo_step() {
    for route in 0..4 {
        let mut editor = Editor::default();
        editor.history = vec!["saved history".into()];
        editor.set("draft 界\r\n👩‍💻 end".into());
        editor.cursor = "draft 界\r\n".len();
        let original = (editor.text.clone(), editor.cursor);
        editor.insert("new ");
        let edited = (editor.text.clone(), editor.cursor);
        for _ in 0..3 {
            empty_input(&mut editor, route);
        }
        assert_eq!((editor.text.clone(), editor.cursor), edited);
        editor.edit(Key::Undo);
        assert_eq!(
            (editor.text.clone(), editor.cursor),
            original,
            "route {route}"
        );
        editor.edit(Key::Redo);
        assert_eq!(
            (editor.text.clone(), editor.cursor),
            edited,
            "route {route}"
        );
        assert_eq!(editor.history, ["saved history"]);
    }
}

#[test]
fn empty_input_preserves_redo_after_undo() {
    for route in 0..4 {
        let mut editor = Editor::default();
        editor.set("unsent 界👩‍💻".into());
        editor.cursor = "unsent 界".len();
        let original = (editor.text.clone(), editor.cursor);
        editor.insert("edited ");
        let edited = (editor.text.clone(), editor.cursor);
        editor.edit(Key::Undo);
        assert_eq!((editor.text.clone(), editor.cursor), original);
        empty_input(&mut editor, route);
        assert_eq!((editor.text.clone(), editor.cursor), original);
        editor.edit(Key::Redo);
        assert_eq!(
            (editor.text.clone(), editor.cursor),
            edited,
            "route {route}"
        );
        editor.edit(Key::Undo);
        assert_eq!(
            (editor.text.clone(), editor.cursor),
            original,
            "route {route}"
        );
    }
}
