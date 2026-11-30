use super::*;
include!("../../tests/fixtures/pi_key_cases.rs");

#[test]
fn complete_pinned_pi_parser_vectors_preserve_explicit_native_differences() {
    assert_eq!(PI_KEY_CASES.len(), 398);
    let differences: Vec<_> = PI_KEY_CASES
        .iter()
        .filter_map(|(bytes, expected)| {
            let actual = decode(bytes).map(|press| press.key.to_string());
            (actual.as_deref() != *expected)
                .then(|| format!("{bytes:?}: Pi/native reference {expected:?}, actual {actual:?}"))
        })
        .collect();
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn identifiers_validate_normalize_and_reject_ambiguous_spelling() {
    for (source, expected) in [
        ("CTRL+Shift+L", "shift+ctrl+l"),
        ("esc", "escape"),
        ("alt+return", "alt+enter"),
        ("pageup", "pageUp"),
        ("ctrl++", "ctrl++"),
        ("+", "+"),
        ("super+plus", "super++"),
        ("界", "界"),
        ("F12", "f12"),
    ] {
        assert_eq!(source.parse::<KeyId>().unwrap().to_string(), expected);
    }
    for bad in [
        "",
        "ctrl+",
        "meta+x",
        "ctrl+ctrl+a",
        "shift+wat",
        "a b",
        "\n",
        "f0",
        "f13",
        "f01",
    ] {
        assert!(bad.parse::<KeyId>().is_err(), "{bad:?}");
    }
}

#[test]
fn empty_modifier_segments_do_not_alias_unmodified_keys() {
    let accepted: Vec<_> = ["+a", "+left", "+plus", "++", "+ctrl+a", "ctrl++a"]
        .into_iter()
        .filter_map(|source| {
            source
                .parse::<KeyId>()
                .ok()
                .map(|key| (source, key.to_string()))
        })
        .collect();
    assert!(accepted.is_empty(), "Accepted malformed keys: {accepted:?}");
    for (source, canonical) in [
        ("+", "+"),
        ("plus", "+"),
        ("ctrl++", "ctrl++"),
        ("ctrl+plus", "ctrl++"),
        ("Alt+Shift+plus", "shift+alt++"),
        ("super++", "super++"),
    ] {
        let key = source.parse::<KeyId>().unwrap();
        assert_eq!(key.to_string(), canonical);
        assert_eq!(canonical.parse::<KeyId>().unwrap(), key);
    }
}

#[test]
fn key_identity_and_literal_text_remain_separate_on_enhanced_layouts() {
    for (bytes, name, text) in [
        ("\x1b[97:65;2u", "shift+a", Some("A")),
        ("\x1b[65;6u", "shift+ctrl+a", None),
        ("\x1b[1078::97;5u", "ctrl+a", None),
        ("\x1b[113::97;5u", "ctrl+q", None),
        ("\x1b[97;193u", "a", Some("a")),
        ("\x1b[57414u", "enter", None),
        ("\x1b[57401u", "2", Some("2")),
        ("\x1b[27;3;13~", "alt+enter", None),
        ("\x1b[1;5:2D", "ctrl+left", None),
        ("\x1b[97;5;42u", "ctrl+a", None),
    ] {
        let key = decode(bytes.as_bytes()).unwrap();
        assert_eq!(key.key.to_string(), name, "{bytes:?}");
        assert_eq!(key.text.as_deref(), text, "{bytes:?}");
    }
    for bytes in [
        "\x1b[97;5:3u",
        "\x1b[97;17u",
        "\x1b[97;0u",
        "\x1b[97;5:9u",
        "\x1b[200~",
        "/quit",
        "\x1b[?1;5D",
        "\x1b[1;5R",
    ] {
        assert!(decode(bytes.as_bytes()).is_none(), "{bytes:?}");
    }
}

#[test]
fn legacy_and_function_packets_are_individual_keys_and_batches_are_literal() {
    for (bytes, name) in [
        ("\x01", "ctrl+a"),
        ("\x1b[H", "home"),
        ("\x1bOH", "home"),
        ("\x08", "backspace"),
        ("\x1b\x08", "alt+backspace"),
        ("\n", "enter"),
        ("\x1b\n", "alt+enter"),
        ("\x1b\r", "alt+enter"),
        ("\x1f", "ctrl+-"),
        ("\x1bOP", "f1"),
        ("\x1b[24~", "f12"),
        ("\x1b[1;6P", "shift+ctrl+f1"),
        ("L", "shift+l"),
        ("界", "界"),
        ("\x1bé", "alt+é"),
    ] {
        assert_eq!(
            decode(bytes.as_bytes()).unwrap().key.to_string(),
            name,
            "{bytes:?}"
        );
    }
    assert!(decode(b"two").is_none());
    assert!(decode(b"\x1b[200~L\x1b[201~").is_none());
}
