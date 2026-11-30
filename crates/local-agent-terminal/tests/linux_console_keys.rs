//! Linux-console F1-F5 protocol values, also recognized by the pinned Pi parser.
//! kbd keymaps/i386/qwerty/defkeymap.map at 3a65b32e179e5b5f088fe40b162c566d4d17fb05.
use local_agent_terminal::{
    editor::{Editor, Input, InputEvent, Key},
    keys,
};

const CONSOLE_KEYS: [(&[u8], &str); 5] = [
    (b"\x1b[[A", "f1"),
    (b"\x1b[[B", "f2"),
    (b"\x1b[[C", "f3"),
    (b"\x1b[[D", "f4"),
    (b"\x1b[[E", "f5"),
];

#[test]
fn console_function_keys_have_physical_names_without_printable_text() {
    for (bytes, name) in CONSOLE_KEYS {
        let press = keys::decode(bytes).expect("Linux-console function key");
        assert_eq!(press.key.to_string(), name);
        assert_eq!(press.text, None);
    }
}

#[test]
fn console_packets_stay_whole_at_every_read_split_and_recover_following_text() {
    for (bytes, _) in CONSOLE_KEYS {
        for split in 0..=bytes.len() {
            let mut input = Input::default();
            let mut events = input.feed_events(&bytes[..split]);
            events.extend(input.feed_events(&[&bytes[split..], b"after"].concat()));
            assert_eq!(
                events,
                [
                    InputEvent::Key {
                        sequence: bytes.to_vec(),
                        key: None,
                    },
                    InputEvent::Text("after".into()),
                ],
                "{bytes:?} at {split}"
            );
        }
    }
}

#[test]
fn unbound_console_function_keys_never_become_semantic_editor_actions() {
    let stream = CONSOLE_KEYS
        .iter()
        .flat_map(|(bytes, _)| bytes.iter().copied())
        .collect::<Vec<_>>();
    let mut input = Input::default();
    assert!(input.feed(&stream).is_empty());
    assert_eq!(input.feed(b"typed"), [Key::Text("typed".into())]);
}

#[test]
fn console_function_keys_do_not_edit_drafts_move_cursors_or_browse_history() {
    let draft = "unsent e\u{301} 👩‍💻 界";
    let mut editor = Editor::default();
    editor.history = vec!["saved prompt".into()];
    editor.set(draft.into());
    let cursor = editor.cursor;
    let mut input = Input::default();
    for (bytes, _) in CONSOLE_KEYS {
        for key in input.feed(bytes) {
            editor.edit(key);
        }
        assert_eq!((editor.text.as_str(), editor.cursor), (draft, cursor));
    }
    for key in input.feed(b"\x1b[A") {
        editor.edit(key);
    }
    assert_eq!(editor.text, "saved prompt");
    for key in input.feed(b"\x1b[B") {
        editor.edit(key);
    }
    assert_eq!((editor.text.as_str(), editor.cursor), (draft, cursor));
}

#[test]
fn clear_discards_a_partial_console_packet_before_new_literal_text() {
    for prefix in [b"\x1b[".as_slice(), b"\x1b[[", b"\x1b[[5", b"\x1b[[6"] {
        let mut input = Input::default();
        assert!(input.feed_events(prefix).is_empty());
        input.clear();
        assert_eq!(
            input.feed_events(b"Atyped"),
            [InputEvent::Text("Atyped".into())]
        );
    }
}

#[test]
fn bracketed_paste_keeps_console_function_sequences_literal() {
    let mut text = b"/quit".to_vec();
    for (bytes, _) in CONSOLE_KEYS {
        text.extend_from_slice(bytes);
    }
    text.extend_from_slice(b"\x1b[[5~\x1b[[6~");
    let stream = [b"\x1b[200~".as_slice(), &text, b"\x1b[201~"].concat();
    for split in 0..=stream.len() {
        let mut input = Input::default();
        let mut keys = input.feed(&stream[..split]);
        keys.extend(input.feed(&stream[split..]));
        assert_eq!(keys, [Key::Paste(String::from_utf8(text.clone()).unwrap())]);
    }
}

#[test]
fn double_bracket_page_aliases_keep_names_actions_and_fragment_boundaries() {
    for (bytes, name) in [
        (b"\x1b[[5~".as_slice(), "pageUp"),
        (b"\x1b[[6~", "pageDown"),
    ] {
        assert_eq!(keys::decode(bytes).unwrap().key.to_string(), name);
        for split in 0..=bytes.len() {
            let mut input = Input::default();
            let mut events = input.feed_events(&bytes[..split]);
            events.extend(input.feed_events(&bytes[split..]));
            assert_eq!(
                events,
                [InputEvent::Key {
                    sequence: bytes.to_vec(),
                    key: Some(if name == "pageUp" {
                        Key::PageUp
                    } else {
                        Key::PageDown
                    }),
                }]
            );
            assert_eq!(input.feed(b"after"), [Key::Text("after".into())]);
        }
    }
}

#[test]
fn existing_function_keys_and_navigation_keep_their_names_and_fallbacks() {
    for (bytes, name) in [
        (b"\x1bOP".as_slice(), "f1"),
        (b"\x1bOQ", "f2"),
        (b"\x1bOR", "f3"),
        (b"\x1bOS", "f4"),
        (b"\x1b[11~", "f1"),
        (b"\x1b[12~", "f2"),
        (b"\x1b[13~", "f3"),
        (b"\x1b[14~", "f4"),
        (b"\x1b[15~", "f5"),
        (b"\x1b[17~", "f6"),
        (b"\x1b[18~", "f7"),
        (b"\x1b[19~", "f8"),
        (b"\x1b[20~", "f9"),
        (b"\x1b[21~", "f10"),
        (b"\x1b[23~", "f11"),
        (b"\x1b[24~", "f12"),
    ] {
        assert_eq!(keys::decode(bytes).unwrap().key.to_string(), name);
        assert!(Input::default().feed(bytes).is_empty());
    }
    assert_eq!(
        Input::default().feed(b"\x1b[A\x1b[B\x1b[C\x1b[D"),
        [Key::Up, Key::Down, Key::Right, Key::Left]
    );
}
