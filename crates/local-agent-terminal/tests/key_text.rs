//! Enhanced keyboard text remains distinct from shortcut identity and paste.
use local_agent_terminal::{
    editor::{Input, InputEvent, Key},
    keys,
};

#[test]
fn associated_text_preserves_actual_unicode_and_separate_shortcut_identity() {
    for (packet, name, text) in [
        ("\x1b[97;2;65u", "shift+a", Some("A")),
        ("\x1b[1078::97;1;1078u", "a", Some("ж")),
        ("\x1b[101;1;101:769u", "e", Some("e\u{301}")),
        ("\x1b[97;193:2;65u", "a", Some("A")),
        ("\x1b[99;5;99u", "ctrl+c", None),
        ("\x1b[97;3;229u", "alt+a", None),
    ] {
        let press = keys::decode(packet.as_bytes()).unwrap();
        assert_eq!(press.key.to_string(), name, "{packet:?}");
        assert_eq!(press.text.as_deref(), text, "{packet:?}");
    }
}

#[test]
fn semantic_and_packet_streams_preserve_text_at_every_read_split() {
    for (packet, text) in [
        ("\x1b[0;;229u", "å"),
        ("\x1b[0;1;30028:101:769u", "界e\u{301}"),
        ("\x1b[97;2;65u", "A"),
        ("\x1b[97:65;2u", "A"),
        ("\x1b[101;1:2;101:769u", "e\u{301}"),
    ] {
        for split in 0..=packet.len() {
            let mut input = Input::default();
            let mut semantic = input.feed(&packet.as_bytes()[..split]);
            semantic.extend(input.feed(&packet.as_bytes()[split..]));
            assert_eq!(semantic, [Key::Text(text.into())], "{packet:?} at {split}");
            let mut input = Input::default();
            let mut events = input.feed_events(&packet.as_bytes()[..split]);
            events.extend(input.feed_events(&packet.as_bytes()[split..]));
            assert_eq!(
                events,
                [InputEvent::Key {
                    sequence: packet.as_bytes().to_vec(),
                    key: Some(Key::Text(text.into())),
                }],
                "{packet:?} at {split}"
            );
        }
    }
    // A pure text event has no invented physical shortcut identity.
    assert!(keys::decode(b"\x1b[0;;229u").is_none());
}

#[test]
fn releases_invalid_text_and_paste_keep_their_distinct_input_contracts() {
    let mut input = Input::default();
    assert_eq!(input.feed(b"\x1b[99;5;99u"), [Key::Cancel]);
    assert!(input.feed(b"\x1b[97;1:3;65u").is_empty());
    assert_eq!(input.feed(b"\x1b[97;1;u"), [Key::Text("a".into())]);
    for packet in [
        "\x1b[97;1;10u",
        "\x1b[97;1;127u",
        "\x1b[97;1;128u",
        "\x1b[97;1;55296u",
        "\x1b[97;1;1114112u",
        "\x1b[97;1;65:u",
        "\x1b[97;1;:65u",
        "\x1b[97;1;65;66u",
    ] {
        assert!(keys::decode(packet.as_bytes()).is_none(), "{packet:?}");
        assert!(
            Input::default().feed(packet.as_bytes()).is_empty(),
            "{packet:?}"
        );
    }
    let literal = "\x1b[0;;229u/quit";
    let paste = format!("\x1b[200~{literal}\x1b[201~");
    assert_eq!(
        Input::default().feed(paste.as_bytes()),
        [Key::Paste(literal.into())]
    );
}

#[test]
fn non_key_unicode_sequences_are_rejected_without_panicking() {
    for packet in ["\x1b[é", "\x1b[界", "\x1b[👩", "\x1b[97;éu"] {
        assert!(keys::decode(packet.as_bytes()).is_none(), "{packet:?}");
    }
}
