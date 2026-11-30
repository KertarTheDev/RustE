use local_agent_core::cache::{Costs, Request, Scan};

fn request(input: u64, read: u64, write: u64, model: &str) -> Request<'_> {
    Request {
        provider: "fixture",
        model,
        input,
        cache_read: read,
        cache_write: write,
        timestamp_ms: Some(0.0),
        costs: Costs {
            input: Some(0.02),
            cache_read: Some(0.001),
            cache_write: Some(0.0),
        },
        cache_read_price: Some(1.0),
    }
}

#[test]
fn recorded_costs_prices_noise_model_changes_and_resets_have_distinct_meanings() {
    let mut scan = Scan::default();
    assert!(scan.observe(request(3000, 1000, 0, "a")).unwrap().is_none());
    let mut next = request(2000, 1000, 0, "b");
    next.timestamp_ms = Some(400_000.0);
    let miss = scan.observe(next).unwrap().unwrap();
    assert_eq!(miss.missed_tokens, 2000);
    assert!((miss.missed_cost.unwrap() - 0.018).abs() < 1e-12);
    assert_eq!(miss.idle_ms, Some(400_000.0));
    assert!(miss.model_changed);
    let mut zero = request(0, 0, 0, "a");
    zero.costs = Costs::default();
    assert!(scan.observe(zero).unwrap().is_none());
    let miss = scan.observe(request(3000, 0, 0, "b")).unwrap().unwrap();
    assert_eq!(miss.missed_tokens, 3000);
    assert_eq!(miss.idle_ms, Some(0.0));
    assert!(!miss.model_changed);
    assert!((miss.missed_cost.unwrap() - 0.017).abs() < 1e-12);
    assert!(scan.observe(request(1024, 0, 0, "a")).unwrap().is_none());
    assert_eq!(scan.totals().miss_count, 2);
    scan.reset();
    assert!(scan.observe(request(3000, 0, 0, "a")).unwrap().is_none());
    assert!(scan.observe(request(3000, 0, 0, "a")).unwrap().is_none());
    scan.incomplete().unwrap();
    assert_eq!(scan.totals().incomplete_records, 1);
    assert!(scan.observe(request(3000, 1, 0, "a")).unwrap().is_none());
}

#[test]
fn unknown_prices_preserve_known_partial_costs_and_incomplete_history_breaks_the_chain() {
    let mut scan = Scan::default();
    scan.observe(request(3000, 2000, 0, "a")).unwrap();
    let mut unknown = request(3000, 0, 0, "a");
    unknown.cache_read_price = None;
    let miss = scan.observe(unknown).unwrap().unwrap();
    assert_eq!(miss.missed_tokens, 3000);
    assert_eq!(miss.missed_cost, None);
    assert_eq!(scan.totals().missed_cost, None);
    assert_eq!(scan.totals().missing_cost_misses, 1);
    let mut known = request(2000, 1000, 0, "a");
    known.timestamp_ms = None;
    let miss = scan.observe(known).unwrap().unwrap();
    assert_eq!(miss.idle_ms, None);
    assert_eq!(miss.missed_tokens, 2000);
    assert!((scan.totals().known_missed_cost - 0.018).abs() < 1e-12);
    assert_eq!(scan.totals().missed_cost, None);
    scan.incomplete().unwrap();
    assert!(scan.observe(request(2000, 1000, 0, "a")).unwrap().is_none());
    assert_eq!(scan.totals().miss_count, 2);
}

#[test]
fn invalid_numeric_metadata_and_overflow_do_not_change_the_scan() {
    let mut scan = Scan::default();
    scan.observe(request(3000, 2000, 0, "a")).unwrap();
    let before = scan.totals().clone();
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let mut value = request(3000, 0, 0, "b");
        value.costs.input = Some(bad);
        assert!(scan.observe(value).is_err());
        assert_eq!(*scan.totals(), before);
    }
    let mut bad = request(3000, 0, 0, "b");
    bad.timestamp_ms = Some(f64::NAN);
    assert!(scan.observe(bad).is_err());
    assert!(scan.observe(request(u64::MAX, 1, 0, "b")).is_err());
    let mut overflow_cost = request(2000, 1, 2000, "b");
    overflow_cost.costs.input = Some(f64::MAX);
    overflow_cost.costs.cache_write = Some(f64::MAX);
    assert!(scan.observe(overflow_cost).is_err());
    assert_eq!(*scan.totals(), before);
    let good = scan.observe(request(3000, 0, 0, "a")).unwrap().unwrap();
    assert!(!good.model_changed);
    assert_eq!(good.missed_tokens, 3000);

    let mut huge = Scan::default();
    huge.observe(request(u64::MAX - 1, 1, 0, "a")).unwrap();
    huge.observe(request(u64::MAX, 0, 0, "a")).unwrap();
    let before = huge.totals().clone();
    assert!(huge.observe(request(u64::MAX, 0, 0, "b")).is_err());
    assert_eq!(*huge.totals(), before);
}

#[test]
fn zero_paid_input_cannot_have_positive_extra_cost_even_without_a_read_price() {
    let mut scan = Scan::default();
    scan.observe(request(1000, 4000, 0, "a")).unwrap();
    let mut next = request(5000, 0, 0, "a");
    next.costs.input = Some(0.0);
    next.costs.cache_write = Some(0.0);
    next.cache_read_price = None;
    let miss = scan.observe(next).unwrap().unwrap();
    assert_eq!(miss.missed_tokens, 5000);
    assert_eq!(miss.missed_cost, Some(0.0));
    assert_eq!(scan.totals().missing_cost_misses, 0);
}
