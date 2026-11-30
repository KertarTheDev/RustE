//! Failed replies are inspection data; these are scripted protocol fixtures.
use local_agent_core::{
    chat::{self, PartialReply, ReplyFailure, ReplyFailureKind, StreamFailureKind},
    overflow::ContextOverflow,
};
use serde_json::{Value, json};
use std::io::{self, Read};

fn event(delta: Value, finish: Value) -> String {
    format!(
        "data: {}\n\n",
        json!({"model":"snapshot-fixture","choices":[{"index":0,"delta":delta,"finish_reason":finish}]})
    )
}
fn prefix() -> String {
    event(
        json!({"content":"accepted é🦀 /quit\n\u{1b}[31m","reasoning_content":"thinking 界",
        "reasoning_details":[{"type":"reasoning.encrypted","data":"opaque original","signature":"sig"}],
        "tool_calls":[{"index":0,"id":"call-0","function":{"name":"lookup","arguments":"{}"}},
                      {"index":3,"function":{"arguments":"{\"unfinished\":"}}]}),
        json!(null),
    )
}
#[test]
fn eof_snapshot_keeps_all_accepted_channels_and_noncontiguous_incomplete_calls() {
    let wire = prefix();
    let failure = chat::parse_stream_with_failure(wire.as_bytes(), &mut |_| Ok(())).unwrap_err();
    assert_eq!(failure.kind, StreamFailureKind::Incomplete);
    assert!(failure.error.to_string().contains("without finish_reason"));
    let partial = failure.partial;
    assert_eq!(partial.text, "accepted é🦀 /quit\n\u{1b}[31m");
    assert_eq!(partial.reasoning, "thinking 界");
    assert_eq!(
        partial.reasoning_field.as_deref(),
        Some("reasoning_content")
    );
    assert_eq!(
        partial.reasoning_details,
        json!([{"type":"reasoning.encrypted","data":"opaque original","signature":"sig"}])
            .as_array()
            .unwrap()
            .clone()
    );
    assert_eq!(
        partial.calls.iter().map(|c| c.index).collect::<Vec<_>>(),
        vec![0, 3]
    );
    assert_eq!(partial.calls[0].arguments, "{}");
    assert_eq!(partial.calls[1].arguments, "{\"unfinished\":");
    assert!(partial.calls[1].id.is_empty() && partial.calls[1].name.is_empty());
    assert_eq!(partial.finish, None);
    assert_eq!(partial.response_model.as_deref(), Some("snapshot-fixture"));
    assert_eq!(partial.usage.reported, Some(false));
    partial.validate().unwrap();
    let encoded = serde_json::to_vec(&partial).unwrap();
    assert_eq!(
        serde_json::from_slice::<PartialReply>(&encoded).unwrap(),
        partial
    );
    let recorded = ReplyFailure {
        kind: ReplyFailureKind::Transient,
        partial: Some(partial),
    };
    recorded.validate().unwrap();
    assert_eq!(
        serde_json::from_slice::<ReplyFailure>(&serde_json::to_vec(&recorded).unwrap()).unwrap(),
        recorded
    );
}
struct Broken<'a> {
    prefix: &'a [u8],
    kind: io::ErrorKind,
}
impl Read for Broken<'_> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if !self.prefix.is_empty() {
            return self.prefix.read(out);
        }
        Err(io::Error::new(self.kind, "SYNTHETIC_PRIVATE_DIAGNOSTIC"))
    }
}
#[test]
fn read_failures_keep_their_category_and_partial_data_without_underlying_diagnostics() {
    let wire = prefix();
    for kind in [
        io::ErrorKind::TimedOut,
        io::ErrorKind::ConnectionReset,
        io::ErrorKind::InvalidData,
        io::ErrorKind::Other,
    ] {
        let failure = chat::parse_stream_with_failure(
            Broken {
                prefix: wire.as_bytes(),
                kind,
            },
            &mut |_| Ok(()),
        )
        .unwrap_err();
        assert_eq!(failure.kind, StreamFailureKind::Read(kind));
        assert_eq!(failure.partial.calls.len(), 2);
        assert_eq!(failure.to_string(), "Assistant stream read failed");
        assert!(!format!("{failure:?}").contains("accepted"));
        assert!(!format!("{failure:?} {failure}").contains("SYNTHETIC_PRIVATE"));
        let legacy = chat::parse_stream(
            Broken {
                prefix: wire.as_bytes(),
                kind,
            },
            &mut |_| Ok(()),
        )
        .unwrap_err();
        assert!(legacy.is::<io::Error>());
        assert_eq!(legacy.to_string(), failure.to_string());
    }
}
#[test]
fn final_validation_failure_restores_duplicate_calls_and_inconsistent_usage() {
    let wire = event(
        json!({"content":"kept despite final validation","tool_calls":[
        {"index":0,"id":"same","function":{"name":"lookup","arguments":"{}"}},
        {"index":1,"id":"same","function":{"name":"lookup","arguments":"{}"}}]}),
        json!("tool_calls"),
    );
    let failure = chat::parse_stream_with_failure(wire.as_bytes(), &mut |_| Ok(())).unwrap_err();
    assert_eq!(failure.kind, StreamFailureKind::Protocol);
    assert_eq!(failure.partial.text, "kept despite final validation");
    assert_eq!(failure.partial.calls.len(), 2);
    assert_eq!(failure.partial.calls[0].id, failure.partial.calls[1].id);
    failure.partial.validate().unwrap();
    let wire = format!(
        "data: {}\n\n",
        json!({"usage":{"prompt_tokens":1,"completion_tokens":2,"prompt_tokens_details":{"cached_tokens":3}},"choices":[{"index":0,"delta":{"content":"kept invalid usage"},"finish_reason":"stop"}]})
    );
    let failure = chat::parse_stream_with_failure(wire.as_bytes(), &mut |_| Ok(())).unwrap_err();
    assert_eq!(failure.kind, StreamFailureKind::Protocol);
    assert_eq!(failure.partial.text, "kept invalid usage");
    assert_eq!(failure.partial.usage.input, 1);
    assert_eq!(failure.partial.usage.cached, 3);
    assert!(failure.partial.usage.validate().is_err());
    failure.partial.validate().unwrap();
}
#[test]
fn consumer_failure_retains_original_typed_error_and_stops_at_the_accepted_delta() {
    let wire = prefix();
    let failure =
        chat::parse_stream_with_failure(wire.as_bytes(), &mut |_| Err(ContextOverflow.into()))
            .unwrap_err();
    assert_eq!(failure.kind, StreamFailureKind::Consumer);
    assert!(failure.error.is::<ContextOverflow>());
    assert_eq!(failure.partial.text, "accepted é🦀 /quit\n\u{1b}[31m");
    assert!(failure.partial.reasoning.is_empty() && failure.partial.calls.is_empty());
    let legacy =
        chat::parse_stream(wire.as_bytes(), &mut |_| Err(ContextOverflow.into())).unwrap_err();
    assert!(legacy.is::<ContextOverflow>());
}
#[test]
fn context_rejection_keeps_partial_data_and_the_original_overflow_type() {
    for error in [
        "event: error\ndata: {\"error\":{\"code\":\"context_length_exceeded\",\"message\":\"SYNTHETIC_PRIVATE\"}}\n\n",
        "data: {\"error\":{\"code\":\"context_length_exceeded\",\"message\":\"SYNTHETIC_PRIVATE\"}}\n\n",
    ] {
        let wire = prefix() + error;
        let failure =
            chat::parse_stream_with_failure(wire.as_bytes(), &mut |_| Ok(())).unwrap_err();
        assert_eq!(failure.kind, StreamFailureKind::ContextOverflow);
        assert!(failure.error.is::<ContextOverflow>());
        assert_eq!(failure.partial.calls.len(), 2);
        assert!(!failure.to_string().contains("SYNTHETIC_PRIVATE"));
        assert!(
            chat::parse_stream(wire.as_bytes(), &mut |_| Ok(()))
                .unwrap_err()
                .is::<ContextOverflow>()
        );
    }
}
#[test]
fn incomplete_events_stay_uninterpreted_and_explicit_done_is_not_a_missing_network_tail() {
    for tail in [
        "data: {\"choices\":",
        "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"NOT_ACCEPTED\"},\"finish_reason\":null}]}",
    ] {
        let wire = prefix() + tail;
        let failure =
            chat::parse_stream_with_failure(wire.as_bytes(), &mut |_| Ok(())).unwrap_err();
        assert_eq!(failure.kind, StreamFailureKind::Incomplete);
        assert!(!failure.partial.text.contains("NOT_ACCEPTED"));
    }
    let wire = prefix() + "data: [DONE]\n\n";
    assert_eq!(
        chat::parse_stream_with_failure(wire.as_bytes(), &mut |_| Ok(()))
            .unwrap_err()
            .kind,
        StreamFailureKind::Protocol
    );
    for tail in ["", "data: [DONE]\n\n"] {
        let wire = event(json!({"content":"complete"}), json!("stop")) + tail;
        let observed = chat::parse_stream_with_failure(wire.as_bytes(), &mut |_| Ok(())).unwrap();
        let original = chat::parse_stream(wire.as_bytes(), &mut |_| Ok(())).unwrap();
        assert_eq!(observed, original);
    }
}
#[test]
fn snapshot_validation_preserves_nonexecution_boundaries_and_refuses_unknown_fields() {
    let wire = prefix();
    let partial = chat::parse_stream_with_failure(wire.as_bytes(), &mut |_| Ok(()))
        .unwrap_err()
        .partial;
    let mut invalid = partial.clone();
    invalid.calls[1].index = 0;
    assert!(invalid.validate().is_err());
    let mut invalid = partial.clone();
    invalid.calls[1].index = 64;
    assert!(invalid.validate().is_err());
    let mut invalid = partial.clone();
    invalid.calls[1].arguments = "x".repeat(chat::MAX_ARGUMENTS + 1);
    assert!(invalid.validate().is_err());
    let mut value = serde_json::to_value(partial).unwrap();
    value["execution_allowed"] = json!(true);
    assert!(serde_json::from_value::<PartialReply>(value).is_err());
}
#[test]
fn converting_a_priced_assistant_preserves_valid_metadata_without_repairing_inconsistency() {
    use local_agent_core::pricing::{ModelCost, Rates, Snapshot};
    let wire = format!(
        "data: {}\n\n",
        json!({"usage":{"prompt_tokens":100,"completion_tokens":1,"prompt_tokens_details":{"cached_tokens":0,"cache_write_tokens":0}},"choices":[{"index":0,"delta":{"content":"already priced"},"finish_reason":"stop"}]})
    );
    let mut message = chat::parse_stream(wire.as_bytes(), &mut |_| Ok(())).unwrap();
    let profile = ModelCost {
        rates: Rates {
            input: 2.0,
            output: 7.0,
            cache_read: 0.2,
            cache_write: 2.0,
        },
        tiers: vec![],
    };
    message.usage.cost = Some(Box::new(
        Snapshot::for_usage("fictional", &profile, &message.usage).unwrap(),
    ));
    message.validate().unwrap();
    let expected = message.usage.clone();
    let mut partial = PartialReply::from(message);
    assert_eq!(partial.usage, expected);
    partial.validate().unwrap();
    partial.usage.input += 1;
    assert!(partial.validate().is_err());
}
