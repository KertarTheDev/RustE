use super::*;
type Coordinates = (usize, usize, usize);
struct Case {
    name: &'static str,
    lines: &'static [&'static str],
    query: &'static str,
    matches: &'static [&'static [Coordinates]],
    keys: &'static [&'static str],
}
struct CacheStep {
    case: Case,
    changed: bool,
}
include!("tests/reference.rs");
include!("tests/fold_reference.rs");
fn lines(values: &[&str]) -> Vec<String> {
    values.iter().map(|s| (*s).into()).collect()
}
fn compare(case: &Case, result: &SearchResult) {
    assert_eq!(result.matches.len(), case.matches.len(), "{}", case.name);
    for (i, (expected, key)) in case.matches.iter().zip(case.keys).enumerate() {
        let hit = result.matches.get(i).unwrap();
        let actual: Vec<_> = hit
            .segments
            .iter()
            .map(|s| (s.row, s.start_col, s.end_col))
            .collect();
        assert_eq!(&actual[..], *expected, "{} match {}", case.name, i);
        assert_eq!(&hit.key(), key, "{} key {}", case.name, i);
        let (first, last) = result.matches.positions(i).unwrap();
        assert_eq!(first, *hit.segments.first().unwrap());
        assert_eq!(last, *hit.segments.last().unwrap());
    }
    assert!(result.matches.get(result.matches.len()).is_none());
}
#[test]
fn actual_original_rendered_search_vectors_and_exact_cache_spelling() {
    assert_eq!(ORIGINAL.len(), 76);
    assert_eq!(CACHE.len(), 10);
    for case in ORIGINAL {
        let mut index = SearchIndex::default();
        let document = lines(case.lines);
        let first = index.search(&document, case.query).unwrap();
        assert!(first.changed);
        compare(case, &first);
        let repeat = index.search(&document.clone(), case.query).unwrap();
        assert!(!repeat.changed);
        compare(case, &repeat);
    }
    let mut index = SearchIndex::default();
    for step in CACHE {
        let result = index
            .search(&lines(step.case.lines), step.case.query)
            .unwrap();
        assert_eq!(result.changed, step.changed, "{}", step.case.name);
        compare(&step.case, &result);
    }
}
#[test]
fn actual_original_method_for_every_unicode17_simple_common_fold() {
    assert_eq!(FOLD_ORIGINAL.len(), 1512);
    for case in FOLD_ORIGINAL {
        compare(
            case,
            &SearchIndex::default()
                .search(&lines(case.lines), case.query)
                .unwrap(),
        );
    }
}
#[test]
fn dense_matches_remain_complete_and_viewport_segments_are_lazy() {
    let source = vec!["a".repeat(200_000), "next a".into()];
    let result = SearchIndex::default().search(&source, "a").unwrap();
    assert_eq!(result.matches.len(), 200_001);
    assert_eq!(
        result.matches.get(199_999).unwrap().segments,
        vec![SearchSegment {
            row: 0,
            start_col: 199_999,
            end_col: 200_000
        }]
    );
    let last: Vec<_> = result.matches.in_rows(1..2).collect();
    assert_eq!(last.len(), 1);
    assert_eq!(last[0].0, 200_000);
    assert_eq!(last[0].1.key(), "1:5:1:6");
    assert_eq!(result.matches.in_rows(2..3).count(), 0);
    assert_eq!(result.matches.in_rows(1..1).count(), 0);
    // A cross-line match is included in each intersecting viewport.
    let across = SearchIndex::default()
        .search(&lines(&["one", "two"]), "one two")
        .unwrap();
    assert_eq!(across.matches.in_rows(0..1).count(), 1);
    assert_eq!(across.matches.in_rows(1..2).count(), 1);
}
#[test]
fn whole_document_budgets_preserve_previous_complete_cache() {
    let limits = SearchLimits {
        source_bytes: 16,
        source_lines: 3,
        code_points: 12,
        query_bytes: 8,
    };
    let mut index = SearchIndex::with_limits(limits);
    let old = lines(&["saved"]);
    assert_eq!(index.search(&old, "saved").unwrap().matches.len(), 1);
    for (doc, query) in [
        (lines(&["long long long long"]), "long"),
        (lines(&["a", "b", "c", "d"]), "d"),
        (lines(&["aaaaaaaaaaaaa"]), "a"),
        (old.clone(), "123456789"),
    ] {
        assert!(
            index
                .search(&doc, query)
                .err()
                .unwrap()
                .to_string()
                .contains("budget")
        );
        let retained = index.search(&old, "saved").unwrap();
        assert!(!retained.changed);
        assert_eq!(retained.matches.len(), 1);
    }
}
#[test]
fn cancelled_replacement_does_not_publish_partial_matches_or_destroy_old_snapshot() {
    let mut index = SearchIndex::default();
    let old = lines(&["old result"]);
    let snapshot = index.search(&old, "old").unwrap();
    let calls = std::cell::Cell::new(0);
    let replacement = vec!["a ".repeat(32_768)];
    assert!(
        index
            .search_cancellable(&replacement, "a", || {
                calls.set(calls.get() + 1);
                calls.get() >= 6
            })
            .is_err()
    );
    assert!(calls.get() >= 6);
    assert_eq!(snapshot.matches.get(0).unwrap().key(), "0:0:0:3");
    assert!(!index.search(&old, "old").unwrap().changed);
    assert_eq!(
        index.search(&replacement, "a").unwrap().matches.len(),
        32_768
    );
    assert_eq!(snapshot.matches.get(0).unwrap().key(), "0:0:0:3");
}
#[test]
fn original_whitespace_is_exact_and_does_not_add_normalization_or_full_folding() {
    let mut index = SearchIndex::default();
    let result = index
        .search(
            &lines(&["alpha\u{85}beta", "Straße STRASSE", "İ I ı", "cafe\u{301}"]),
            "alpha beta",
        )
        .unwrap();
    assert!(result.matches.is_empty());
    assert_eq!(index.search(&lines(&["ß"]), "ss").unwrap().matches.len(), 0);
    assert_eq!(index.search(&lines(&["İ"]), "i").unwrap().matches.len(), 0);
    assert_eq!(index.search(&lines(&["ı"]), "I").unwrap().matches.len(), 0);
    assert_eq!(
        index
            .search(&lines(&["cafe\u{301}"]), "café")
            .unwrap()
            .matches
            .len(),
        0
    );
    assert_eq!(
        index
            .search(&lines(&["alpha\u{feff}beta"]), " alpha\u{a0} beta ")
            .unwrap()
            .matches
            .len(),
        1
    );
}

#[test]
fn visible_highlights_coalesce_scalar_hits_and_materialize_only_requested_rows() {
    let matched = SearchIndex::default()
        .search(&lines(&["e\u{301}\u{301}", "next"]), "\u{301}")
        .unwrap();
    assert_eq!(matched.matches.len(), 2);
    assert_eq!(
        matched.matches.highlights(0..1, Some(1)),
        vec![SearchHighlight {
            row: 0,
            start_col: 0,
            end_col: 1,
            current: true
        }]
    );
    assert!(matched.matches.highlights(1..2, Some(1)).is_empty());
    let across = SearchIndex::default()
        .search(&lines(&["alpha", "beta"]), "alpha beta")
        .unwrap();
    assert_eq!(
        across.matches.highlights(1..2, Some(0)),
        vec![SearchHighlight {
            row: 1,
            start_col: 0,
            end_col: 4,
            current: true
        }]
    );
    let dense = SearchIndex::default()
        .search(&["a".repeat(200_000), "a a".into()], "a")
        .unwrap();
    assert_eq!(dense.matches.len(), 200_002);
    assert_eq!(
        dense.matches.highlights(1..2, Some(200_001)),
        vec![
            SearchHighlight {
                row: 1,
                start_col: 0,
                end_col: 1,
                current: false
            },
            SearchHighlight {
                row: 1,
                start_col: 2,
                end_col: 3,
                current: true
            }
        ]
    );
    assert!(dense.matches.positions(dense.matches.len()).is_none());
}
