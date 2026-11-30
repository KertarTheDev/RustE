// Fictional offline rates; actual pinned Pi expected values, not real invoices.
use local_agent_core::{
    chat::{Usage, UsageDetails},
    pricing::{self, Counts, ModelCost, PriceBook, Rates, Snapshot, Tier},
};
use serde_json::{Value, json};
fn rates(input: f64, read: f64, write: f64) -> Rates {
    Rates {
        input,
        output: 7.0,
        cache_read: read,
        cache_write: write,
    }
}
fn usage(input: u64, output: u64, read: u64, write: u64) -> Usage {
    Usage {
        input,
        output,
        cached: read,
        reported: Some(true),
        details: Some(UsageDetails {
            input_reported: true,
            output_reported: true,
            cache_read_reported: true,
            cache_write_reported: true,
            cache_write: write,
        }),
        cost: None,
    }
}
#[test]
fn complete_costs_match_all_actual_pinned_pi_tiers_and_one_hour_write_cases() {
    let fixture: Value = serde_json::from_str(include_str!("fixtures/pi-pricing.json")).unwrap();
    assert_eq!(fixture["calculation_stubbed"], false);
    assert_eq!(fixture["provider_requests"], 0);
    assert_eq!(fixture["cases"].as_array().unwrap().len(), 41);
    for case in fixture["cases"].as_array().unwrap() {
        let schedule: ModelCost = serde_json::from_value(case["schedule"].clone()).unwrap();
        let counts: Counts = serde_json::from_value(case["counts"].clone()).unwrap();
        let actual = serde_json::to_value(schedule.calculate(counts).unwrap()).unwrap();
        for key in ["input", "output", "cache_read", "cache_write", "total"] {
            let actual = actual[key].as_f64().unwrap();
            let expected = case["expected"][key].as_f64().unwrap();
            assert!(
                (actual - expected).abs() <= 1e-12 * expected.abs().max(1.0),
                "{} {key}: {actual} != {expected}",
                case["name"]
            );
        }
    }
}
#[test]
fn missing_cache_breakdowns_keep_unequal_prices_unknown_and_equal_prices_determinate() {
    let profile = ModelCost {
        rates: rates(2.0, 0.2, 2.0),
        tiers: vec![],
    };
    let mut value = usage(10000, 7, 1000, 0);
    let full = Snapshot::for_usage("actual", &profile, &value).unwrap();
    assert!(full.estimated.total.is_some());
    value.details.as_mut().unwrap().cache_write_reported = false;
    let missing_write = Snapshot::for_usage("actual", &profile, &value).unwrap();
    assert_eq!(missing_write.estimated.input, None);
    assert_eq!(missing_write.estimated.cache_write, None);
    assert_eq!(missing_write.estimated.paid, full.estimated.paid);
    assert_eq!(missing_write.estimated.total, full.estimated.total);
    value.cached = 0;
    value.details.as_mut().unwrap().cache_read_reported = false;
    let unknown = Snapshot::for_usage("actual", &profile, &value).unwrap();
    assert_eq!(unknown.estimated.total, None);
    let uniform = ModelCost {
        rates: rates(2.0, 2.0, 2.0),
        tiers: vec![],
    };
    let known = Snapshot::for_usage("actual", &uniform, &value).unwrap();
    assert!((known.estimated.total.unwrap() - 0.020049).abs() < 1e-12);
    let free = ModelCost {
        rates: Rates {
            input: 0.0,
            output: 0.0,
            cache_read: 0.0,
            cache_write: 0.0,
        },
        tiers: vec![],
    };
    assert_eq!(
        Snapshot::for_usage("actual", &free, &value)
            .unwrap()
            .estimated
            .total,
        Some(0.0)
    );
    value.reported = Some(false);
    value.output = 0;
    value.details.as_mut().unwrap().output_reported = false;
    let book = PriceBook::from([("requested".into(), free)]);
    pricing::annotate(&book, "requested", None, &mut value).unwrap();
    assert!(value.cost.is_none());
}
#[test]
fn exact_response_prices_and_saved_tier_schedules_survive_later_configuration_changes() {
    let profile = ModelCost {
        rates: rates(2.0, 0.2, 2.0),
        tiers: vec![Tier {
            input_tokens_above: 1000,
            rates: rates(4.0, 0.4, 4.0),
        }],
    };
    let mut book = PriceBook::from([("requested".into(), profile.clone())]);
    let mut value = usage(5000, 7, 1000, 0);
    pricing::annotate(&book, "requested", Some("unknown-alias"), &mut value).unwrap();
    assert!(value.cost.is_none());
    book.insert("actual".into(), profile);
    pricing::annotate(&book, "requested", Some("actual"), &mut value).unwrap();
    let saved = serde_json::to_vec(&value).unwrap();
    assert_eq!(value.cost.as_ref().unwrap().model, "actual");
    assert_eq!(
        value.cost.as_ref().unwrap().schedule.selected(5000).input,
        4.0
    );
    book.get_mut("actual").unwrap().tiers[0].rates.input = 900.0;
    assert_eq!(serde_json::to_vec(&value).unwrap(), saved);
    let restored: Usage = serde_json::from_slice(&saved).unwrap();
    restored.validate().unwrap();
    assert_eq!(restored, value);
}
#[test]
fn invalid_schedules_counters_and_saved_estimates_refuse_without_silent_repricing() {
    let profile = ModelCost {
        rates: rates(2.0, 0.2, 3.0),
        tiers: vec![],
    };
    for bad in [-1.0, f64::NAN, f64::INFINITY, 1e13] {
        let mut invalid = profile.clone();
        invalid.rates.input = bad;
        assert!(invalid.validate().is_err());
    }
    let mut invalid = profile.clone();
    invalid.tiers = vec![
        Tier {
            input_tokens_above: 1,
            rates: profile.rates
        };
        2
    ];
    assert!(invalid.validate().is_err());
    assert!(
        profile
            .calculate(Counts {
                input: u64::MAX,
                cache_read: 1,
                ..Counts::default()
            })
            .is_err()
    );
    assert!(
        profile
            .calculate(Counts {
                cache_write: 1,
                cache_write_1h: 2,
                ..Counts::default()
            })
            .is_err()
    );
    let mut value = usage(100, 7, 10, 2);
    value.cost = Some(Box::new(
        Snapshot::for_usage("actual", &profile, &value).unwrap(),
    ));
    value.validate().unwrap();
    let saved = value.clone();
    value.cost.as_mut().unwrap().estimated.total = Some(999.0);
    assert!(value.validate().is_err());
    value = saved.clone();
    value.cost.as_mut().unwrap().version = 2;
    assert!(value.validate().is_err());
    value = saved.clone();
    value.details.as_mut().unwrap().cache_write = 200;
    assert!(value.validate().is_err());
    value = saved;
    value.details.as_mut().unwrap().input_reported = false;
    assert!(value.validate().is_err());
    assert!(
        serde_json::from_value::<ModelCost>(
            json!({"rates":{"input":1,"output":1,"cache_read":1,"cache_write":1},"unexpected":true})
        )
        .is_err()
    );
}
