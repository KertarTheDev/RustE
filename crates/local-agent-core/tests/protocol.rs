//! Standalone generic protocol checks; no HTTP client or photo runtime.
use local_agent_core::{
    chat::{self, Delta, Finish, Usage},
    overflow::ContextOverflow,
};
use serde_json::json;
use std::io::Read;

struct Bytes<'a>(&'a [u8]);
impl Read for Bytes<'_> {
    fn read(&mut self, output: &mut [u8]) -> std::io::Result<usize> {
        if self.0.is_empty() || output.is_empty() {
            return Ok(0);
        }
        output[0] = self.0[0];
        self.0 = &self.0[1..];
        Ok(1)
    }
}
fn event(delta: serde_json::Value, finish: serde_json::Value) -> String {
    format!(
        "data: {}\r\n\r\n",
        json!({"model":"standalone-fixture","choices":[{"index":0,"delta":delta,"finish_reason":finish}]})
    )
}
#[test]
fn generic_stream_preserves_fragmented_text_and_complete_tool_arguments() {
    let wire = event(
        json!({"content":"ready é🦀","tool_calls":[{"index":0,"id":"echo-1","function":{"name":"echo","arguments":"{\"text\":\""}}]}),
        json!(null),
    ) + &event(
        json!({"tool_calls":[{"index":0,"function":{"arguments":"hello\"}"}}]}),
        json!("tool_calls"),
    ) + "data: [DONE]\r\n\r\n";
    let mut deltas = vec![];
    let reply = chat::parse_stream(Bytes(wire.as_bytes()), &mut |delta| {
        deltas.push(delta);
        Ok(())
    })
    .unwrap();
    assert_eq!(reply.text, "ready é🦀");
    assert_eq!(reply.finish, Finish::ToolCalls);
    assert_eq!(reply.calls[0].name, "echo");
    assert_eq!(reply.calls[0].params().unwrap(), json!({"text":"hello"}));
    assert_eq!(
        deltas
            .iter()
            .filter(|delta| matches!(delta, Delta::Tool { .. }))
            .count(),
        2
    );
}
#[test]
fn incomplete_streams_and_provider_errors_keep_their_typed_failure_contract() {
    let partial = event(
        json!({"tool_calls":[{"index":0,"id":"echo-1","function":{"name":"echo","arguments":"{}"}}]}),
        json!(null),
    );
    assert!(chat::parse_stream(partial.as_bytes(), &mut |_| Ok(())).is_err());
    for (code, context) in [("context_length_exceeded", true), ("rate_limit", false)] {
        let wire = format!(
            "event: error\ndata: {}\n\n",
            json!({"error":{"code":code,"message":"synthetic-provider-detail"}})
        );
        let error = chat::parse_stream(wire.as_bytes(), &mut |_| Ok(())).unwrap_err();
        assert_eq!(error.is::<ContextOverflow>(), context);
        assert!(!error.to_string().contains("synthetic-provider-detail"));
    }
}

#[test]
fn usage_distinguishes_missing_partial_and_explicit_zero_reports() {
    for (usage, reported, input, output) in [
        (None, false, 0, 0),
        (Some(json!(null)), false, 0, 0),
        (Some(json!({})), false, 0, 0),
        (Some(json!({"prompt_tokens": 9})), false, 9, 0),
        (Some(json!({"completion_tokens": 3})), false, 0, 3),
        (
            Some(json!({"prompt_tokens": 0,"completion_tokens": 0})),
            true,
            0,
            0,
        ),
        (
            Some(json!({"prompt_tokens": 9,"completion_tokens": 3})),
            true,
            9,
            3,
        ),
    ] {
        for choice_usage in [false, true] {
            let mut chunk =
                json!({"choices":[{"index":0,"delta":{"content":"ok"},"finish_reason":"stop"}]});
            if let Some(usage) = &usage {
                if choice_usage {
                    chunk["choices"][0]["usage"] = usage.clone();
                } else {
                    chunk["usage"] = usage.clone();
                }
            }
            let wire = format!("data: {chunk}\n\ndata: [DONE]\n\n");
            let answer = chat::parse_stream(Bytes(wire.as_bytes()), &mut |_| Ok(())).unwrap();
            assert_eq!(answer.usage.reported, Some(reported));
            assert_eq!((answer.usage.input, answer.usage.output), (input, output));
        }
    }
}

#[test]
fn legacy_usage_roundtrips_without_new_fields_and_preserves_unknown_coverage() {
    let legacy = json!({"input": 12, "output": 3, "cached": 8});
    let usage: Usage = serde_json::from_value(legacy.clone()).unwrap();
    assert_eq!(usage.reported, None);
    assert_eq!(serde_json::to_value(usage).unwrap(), legacy);
    assert!(
        serde_json::from_value::<Usage>(json!({"input":0,"output":0,"cached":0,"reported":"yes"}))
            .is_err()
    );
}

#[test]
fn usage_chunks_merge_explicit_counters_and_keep_cache_aliases_and_write_coverage() {
    for (cache, expected) in [
        (
            json!({"prompt_tokens_details":{"cached_tokens":60,"cache_write_tokens":20},"prompt_cache_hit_tokens":50,"cached_tokens":40}),
            60,
        ),
        (json!({"prompt_cache_hit_tokens":50}), 50),
        (json!({"cached_tokens":40}), 40),
    ] {
        let first = json!({"choices":[{"index":0,"delta":{"content":"ok"},"finish_reason":"stop"}],"usage":{"prompt_tokens":100}});
        let mut second = cache;
        second["completion_tokens"] = json!(7);
        second["cost"] = json!({"total":99999,"rates":"untrusted"});
        let wire = format!(
            "data: {first}\n\ndata: {}\n\ndata: {}\n\ndata: [DONE]\n\n",
            json!({"choices":[],"usage":second}),
            json!({"choices":[],"usage":{"completion_tokens":null}})
        );
        let answer = chat::parse_stream(wire.as_bytes(), &mut |_| Ok(())).unwrap();
        assert_eq!(answer.usage.input, 100);
        assert_eq!(answer.usage.output, 7);
        assert_eq!(answer.usage.cached, expected);
        assert_eq!(answer.usage.reported, Some(true));
        let details = answer.usage.details.unwrap();
        assert!(details.cache_read_reported && details.input_reported && details.output_reported);
        assert_eq!(details.cache_write_reported, expected == 60);
        assert_eq!(details.cache_write, if expected == 60 { 20 } else { 0 });
        assert!(answer.usage.cost.is_none());
    }
}
#[test]
fn inconsistent_cache_subsets_and_invalid_numeric_usage_never_publish_a_complete_reply() {
    for usage in [
        json!({"prompt_tokens":10,"completion_tokens":1,"prompt_tokens_details":{"cached_tokens":8,"cache_write_tokens":3}}),
        json!({"prompt_tokens":10,"completion_tokens":1,"prompt_cache_hit_tokens":-1}),
        json!({"prompt_tokens":10,"completion_tokens":1,"cached_tokens":"0"}),
        json!({"prompt_tokens":10,"completion_tokens":1,"prompt_tokens_details":"bad"}),
    ] {
        let wire = format!(
            "data: {}\n\ndata: [DONE]\n\n",
            json!({"choices":[{"index":0,"delta":{"content":"saved"},"finish_reason":"stop"}],"usage":usage})
        );
        assert!(chat::parse_stream(wire.as_bytes(), &mut |_| Ok(())).is_err());
    }
}
