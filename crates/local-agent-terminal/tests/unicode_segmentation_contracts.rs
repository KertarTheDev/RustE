// Finite regression controls; immutable packaged reference data retains its upstream notices.
use unicode_segmentation::{GraphemeCursor, GraphemeIncomplete, UnicodeSegmentation};

#[rustfmt::skip]
#[path = "fixtures/unicode_segmentation_testdata.rs"]
mod reference;

#[test]
fn reset_after_precontext_matches_a_fresh_cursor() {
    let text = "🇺🇸🇺🇸🇺🇸";
    let mut cursor = GraphemeCursor::new(8, text.len(), true);
    assert_eq!(
        cursor.is_boundary(&text[4..], 4),
        Err(GraphemeIncomplete::PreContext(4))
    );
    cursor.set_cursor(12);
    let mut fresh = GraphemeCursor::new(12, text.len(), true);
    assert_eq!(cursor.is_boundary(text, 0), fresh.is_boundary(text, 0));
}

#[test]
fn reset_after_next_chunk_advances_from_the_new_position() {
    let text = "ab";
    let mut cursor = GraphemeCursor::new(0, text.len(), true);
    assert_eq!(
        cursor.next_boundary("a", 0),
        Err(GraphemeIncomplete::NextChunk)
    );
    cursor.set_cursor(0);
    assert_eq!(cursor.next_boundary(text, 0), Ok(Some(1)));
}

#[test]
fn reset_after_previous_chunk_retreats_from_the_new_position() {
    let text = "abcd";
    let mut cursor = GraphemeCursor::new(3, text.len(), true);
    assert_eq!(
        cursor.prev_boundary(&text[2..], 2),
        Err(GraphemeIncomplete::PrevChunk)
    );
    cursor.set_cursor(3);
    assert_eq!(cursor.prev_boundary(text, 0), Ok(Some(2)));
}

#[test]
fn empty_sentence_bounds_have_a_valid_hint() {
    assert_eq!("".split_sentence_bounds().size_hint(), (0, Some(0)));
}

#[test]
fn empty_sentence_indices_have_a_valid_hint() {
    assert_eq!("".split_sentence_bound_indices().size_hint(), (0, Some(0)));
}

#[test]
fn empty_filtered_sentences_have_a_valid_hint() {
    assert_eq!("".unicode_sentences().size_hint(), (0, Some(0)));
}

#[test]
fn exhausted_sentence_bounds_do_not_advertise_nonexistent_items() {
    let mut iter = "ab".split_sentence_bounds();
    assert_eq!(iter.next(), Some("ab"));
    assert_eq!(iter.next(), None);
    let remaining = iter.clone().count();
    assert!(iter.size_hint().0 <= remaining);
}

#[test]
fn exhausted_sentence_indices_do_not_advertise_nonexistent_items() {
    let mut iter = "ab".split_sentence_bound_indices();
    assert_eq!(iter.next(), Some((0, "ab")));
    assert_eq!(iter.next(), None);
    assert!(iter.size_hint().0 <= iter.clone().count());
}

#[test]
fn an_unsuspended_reset_matches_fresh_forward_and_backward_queries() {
    let text = "a e\u{301} 👩‍💻 🇺🇸";
    for offset in text.char_indices().map(|(at, _)| at).chain([text.len()]) {
        let mut cursor = GraphemeCursor::new(0, text.len(), true);
        cursor.set_cursor(offset);
        let mut fresh = GraphemeCursor::new(offset, text.len(), true);
        assert_eq!(cursor.next_boundary(text, 0), fresh.next_boundary(text, 0));
        cursor.set_cursor(offset);
        fresh = GraphemeCursor::new(offset, text.len(), true);
        assert_eq!(cursor.prev_boundary(text, 0), fresh.prev_boundary(text, 0));
    }
}

#[test]
fn packaged_grapheme_partitions_match_forward_and_backward_iteration() {
    for (text, expected) in reference::TEST_SAME {
        for extended in [false, true] {
            assert!(text.graphemes(extended).eq(expected.iter().copied()));
            assert!(
                text.graphemes(extended)
                    .rev()
                    .eq(expected.iter().copied().rev())
            );
        }
    }
    for (text, extended, legacy) in reference::TEST_DIFF {
        for (flag, expected) in [(true, extended), (false, legacy)] {
            assert!(text.graphemes(flag).eq(expected.iter().copied()));
            assert!(
                text.graphemes(flag)
                    .rev()
                    .eq(expected.iter().copied().rev())
            );
        }
    }
}

#[test]
fn packaged_word_partitions_and_offsets_match_in_both_directions() {
    for (text, expected) in reference::TEST_WORD {
        assert!(text.split_word_bounds().eq(expected.iter().copied()));
        assert!(
            text.split_word_bounds()
                .rev()
                .eq(expected.iter().copied().rev())
        );
        let mut at = 0;
        let positions = expected
            .iter()
            .map(|part| {
                let result = (at, *part);
                at += part.len();
                result
            })
            .collect::<Vec<_>>();
        assert!(
            text.split_word_bound_indices()
                .eq(positions.iter().copied())
        );
        assert!(
            text.split_word_bound_indices()
                .rev()
                .eq(positions.iter().copied().rev())
        );
    }
}

#[test]
fn packaged_sentence_partitions_match_forward_iteration() {
    for (text, expected) in reference::TEST_SENTENCE {
        assert!(text.split_sentence_bounds().eq(expected.iter().copied()));
    }
}

fn check_hints<I: Iterator + Clone>(mut iter: I) {
    loop {
        let count = iter.clone().count();
        let (lower, upper) = iter.size_hint();
        assert!(lower <= count, "lower {lower} exceeds remaining {count}");
        assert!(upper.is_none_or(|upper| count <= upper));
        if iter.next().is_none() {
            assert_eq!(iter.size_hint(), (0, Some(0)));
            assert!(iter.next().is_none());
            break;
        }
    }
}

#[test]
fn sentence_hints_bound_every_remaining_suffix_and_filtered_iterator() {
    for text in reference::TEST_SENTENCE
        .iter()
        .map(|(text, _)| *text)
        .chain([
            "",
            "a",
            "ab",
            ".",
            "👩‍💻",
            "One. Two! Three?",
            "\r\n",
            "é. 中!",
        ])
    {
        check_hints(text.split_sentence_bounds());
        check_hints(text.split_sentence_bound_indices());
        check_hints(text.unicode_sentences());
    }
}

fn check_suspended_resets(text: &str, suspended: GraphemeCursor, extended: bool) {
    for offset in text.char_indices().map(|(at, _)| at).chain([text.len()]) {
        if offset == suspended.cur_cursor() {
            continue;
        }
        let mut reset = suspended.clone();
        reset.set_cursor(offset);
        let fresh = GraphemeCursor::new(offset, text.len(), extended);
        assert_eq!(
            reset.clone().is_boundary(text, 0),
            fresh.clone().is_boundary(text, 0)
        );
        assert_eq!(
            reset.clone().next_boundary(text, 0),
            fresh.clone().next_boundary(text, 0)
        );
        assert_eq!(
            reset.prev_boundary(text, 0),
            fresh.clone().prev_boundary(text, 0)
        );
    }
}

#[test]
fn changed_positions_discard_all_three_suspended_query_states() {
    for extended in [false, true] {
        let text = "🇺🇸🇺🇸🇺🇸";
        let mut context = GraphemeCursor::new(8, text.len(), extended);
        assert_eq!(
            context.is_boundary(&text[4..], 4),
            Err(GraphemeIncomplete::PreContext(4))
        );
        check_suspended_resets(text, context, extended);

        let mut forward = GraphemeCursor::new(0, 2, extended);
        assert_eq!(
            forward.next_boundary("a", 0),
            Err(GraphemeIncomplete::NextChunk)
        );
        check_suspended_resets("ab", forward, extended);

        let mut backward = GraphemeCursor::new(3, 4, extended);
        assert_eq!(
            backward.prev_boundary("cd", 2),
            Err(GraphemeIncomplete::PrevChunk)
        );
        check_suspended_resets("abcd", backward, extended);
    }
}

#[test]
fn setting_the_same_position_preserves_chunk_and_context_resumption() {
    for extended in [false, true] {
        let text = "🇺🇸🇺🇸🇺🇸";
        let mut context = GraphemeCursor::new(8, text.len(), extended);
        assert_eq!(
            context.is_boundary(&text[4..], 4),
            Err(GraphemeIncomplete::PreContext(4))
        );
        context.set_cursor(context.cur_cursor());
        assert_eq!(
            context.is_boundary(&text[4..], 4),
            Err(GraphemeIncomplete::PreContext(4))
        );
        context.provide_context(&text[..4], 0);
        assert_eq!(context.is_boundary(&text[4..], 4), Ok(true));

        let mut forward = GraphemeCursor::new(0, 2, extended);
        assert_eq!(
            forward.next_boundary("a", 0),
            Err(GraphemeIncomplete::NextChunk)
        );
        forward.set_cursor(forward.cur_cursor());
        // Resuming first resolves the pending boundary at offset one.
        assert_eq!(forward.next_boundary("b", 1), Ok(Some(1)));
        assert_eq!(forward.next_boundary("b", 1), Ok(Some(2)));

        let mut backward = GraphemeCursor::new(3, 4, extended);
        assert_eq!(
            backward.prev_boundary("cd", 2),
            Err(GraphemeIncomplete::PrevChunk)
        );
        backward.set_cursor(backward.cur_cursor());
        // The pending offset-two boundary precedes the next backward step.
        assert_eq!(backward.prev_boundary("ab", 0), Ok(Some(2)));
        assert_eq!(backward.prev_boundary("ab", 0), Ok(Some(1)));
    }
}
