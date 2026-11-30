//! Legacy aliases omitted from the original finite Pi key corpus.
use local_agent_terminal::{
    editor::{Editor, Input, InputEvent, Key},
    keys::{self, KeyId},
};

const ALIASES: [(&[u8], &str); 24] = [
    (b"\x1b[a", "shift+up"),
    (b"\x1b[b", "shift+down"),
    (b"\x1b[c", "shift+right"),
    (b"\x1b[d", "shift+left"),
    (b"\x1b[e", "shift+clear"),
    (b"\x1bOa", "ctrl+up"),
    (b"\x1bOb", "ctrl+down"),
    (b"\x1bOc", "ctrl+right"),
    (b"\x1bOd", "ctrl+left"),
    (b"\x1bOe", "ctrl+clear"),
    (b"\x1b[2$", "shift+insert"),
    (b"\x1b[3$", "shift+delete"),
    (b"\x1b[5$", "shift+pageUp"),
    (b"\x1b[6$", "shift+pageDown"),
    (b"\x1b[7$", "shift+home"),
    (b"\x1b[8$", "shift+end"),
    (b"\x1b[2^", "ctrl+insert"),
    (b"\x1b[3^", "ctrl+delete"),
    (b"\x1b[5^", "ctrl+pageUp"),
    (b"\x1b[6^", "ctrl+pageDown"),
    (b"\x1b[7^", "ctrl+home"),
    (b"\x1b[8^", "ctrl+end"),
    (b"\x1b[E", "clear"),
    (b"\x1bOE", "clear"),
];

#[test]
fn pi_legacy_aliases_decode_to_roundtrippable_shortcuts_without_text() {
    for (bytes, name) in ALIASES {
        let key = keys::decode(bytes).expect(name);
        assert_eq!(key.key.to_string(), name);
        assert_eq!(key.text, None);
        assert_eq!(name.parse::<KeyId>().unwrap(), key.key);
    }
}

#[test]
fn every_alias_stays_whole_at_every_split_and_preserves_following_text() {
    for (bytes, name) in ALIASES {
        for split in 0..=bytes.len() {
            let mut input = Input::default();
            let mut events = input.feed_events(&bytes[..split]);
            events.extend(input.feed_events(&[&bytes[split..], b"after"].concat()));
            assert_eq!(events.len(), 2, "{name} at {split}: {events:?}");
            assert!(matches!(&events[0], InputEvent::Key { sequence, .. } if sequence == bytes));
            assert_eq!(
                events[1],
                InputEvent::Text("after".into()),
                "{name} at {split}"
            );
        }
    }
}

#[test]
fn dollar_terminated_keys_finish_without_waiting_for_another_character() {
    for (bytes, name) in ALIASES
        .iter()
        .filter(|(bytes, _)| bytes.last() == Some(&b'$'))
    {
        let mut input = Input::default();
        assert!(
            matches!(input.feed_events(bytes).as_slice(),
            [InputEvent::Key { sequence, .. }] if sequence.as_slice() == *bytes),
            "{name}"
        );
        assert_eq!(input.feed(b"X"), [Key::Text("X".into())]);
    }
}

#[test]
fn semantic_callers_keep_navigation_and_never_treat_clear_as_erasing_text() {
    for (bytes, expected) in [
        (b"\x1b[a".as_slice(), Some(Key::Up)),
        (b"\x1b[b", Some(Key::Down)),
        (b"\x1b[c", Some(Key::Right)),
        (b"\x1b[d", Some(Key::Left)),
        (b"\x1bOa", Some(Key::Up)),
        (b"\x1bOb", Some(Key::Down)),
        (b"\x1bOc", Some(Key::WordRight)),
        (b"\x1bOd", Some(Key::WordLeft)),
        (b"\x1b[3$", Some(Key::Delete)),
        (b"\x1b[3^", Some(Key::Delete)),
        (b"\x1b[5$", Some(Key::PageUp)),
        (b"\x1b[5^", Some(Key::PageUp)),
        (b"\x1b[6$", Some(Key::PageDown)),
        (b"\x1b[6^", Some(Key::PageDown)),
        (b"\x1b[7$", Some(Key::Home)),
        (b"\x1b[7^", Some(Key::Home)),
        (b"\x1b[8$", Some(Key::End)),
        (b"\x1b[8^", Some(Key::End)),
        (b"\x1b[2$", None),
        (b"\x1b[2^", None),
        (b"\x1b[E", None),
        (b"\x1bOE", None),
        (b"\x1b[e", None),
        (b"\x1bOe", None),
    ] {
        assert_eq!(
            Input::default().feed(bytes),
            expected.into_iter().collect::<Vec<_>>()
        );
    }
}

#[test]
fn legacy_delete_does_not_consume_the_character_typed_after_it() {
    let mut editor = Editor::default();
    editor.set("a界👩‍💻z".into());
    editor.cursor = 1;
    let mut input = Input::default();
    for key in input.feed(b"\x1b[3$X") {
        editor.edit(key);
    }
    assert_eq!(editor.text, "aX👩‍💻z");
    assert_eq!(editor.cursor, 2);
}

#[test]
fn paste_keeps_all_legacy_aliases_and_command_text_literal_at_every_split() {
    let mut literal = b"/quit".to_vec();
    for (bytes, _) in ALIASES {
        literal.extend_from_slice(bytes);
    }
    let stream = [b"\x1b[200~".as_slice(), &literal, b"\x1b[201~"].concat();
    for split in 0..=stream.len() {
        let mut input = Input::default();
        let mut keys = input.feed(&stream[..split]);
        keys.extend(input.feed(&stream[split..]));
        assert_eq!(
            keys,
            [Key::Paste(String::from_utf8(literal.clone()).unwrap())]
        );
    }
}

#[test]
fn clearing_partial_legacy_packets_preserves_new_literal_input() {
    for prefix in [b"\x1b[".as_slice(), b"\x1b[3", b"\x1bO"] {
        let mut input = Input::default();
        assert!(input.feed_events(prefix).is_empty());
        input.clear();
        assert_eq!(input.feed(b"X"), [Key::Text("X".into())]);
    }
}
