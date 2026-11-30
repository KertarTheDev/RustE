//! Scripted current provider failures; no model/visual accuracy is measured.
use local_agent_core::{
    chat::{ReplyFailureKind, StreamFailureKind, parse_stream_with_failure},
    retry::{MAX_ERROR_BYTES, classify_provider_error, classify_text, is_retryable_error},
};
use serde_json::{Value, json};
#[test]
fn complete_pinned_pi_error_patterns_match_including_optional_utf16_dots_and_quota_precedence() {
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/pi_retry_classifier_reference.json")).unwrap();
    assert!(fixture["cases"].as_array().unwrap().len() > 200);
    for case in fixture["cases"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        assert_eq!(
            is_retryable_error(text),
            case["expected"].as_bool().unwrap(),
            "{text:?}"
        );
    }
}
#[test]
fn native_account_limit_aliases_precede_status_fallback_without_changing_the_pi_matcher() {
    for code in [
        "quota_exceeded",
        "QuotaExceededError",
        "quota-exceeded",
        "insufficientQuota",
        "OutOfBudgetError",
    ] {
        let value = json!({"error":{"code":code,"message":"503 provider returned error"}});
        assert_eq!(
            classify_provider_error(&value, true),
            ReplyFailureKind::Permanent,
            "{code}"
        );
        assert_eq!(
            classify_provider_error(&value, false),
            ReplyFailureKind::Permanent,
            "{code}"
        );
    }
    assert!(is_retryable_error("quota_exceeded 503"));
    assert_eq!(
        classify_provider_error(&json!({"error":{"code":"rate_limit_exceeded"}}), true),
        ReplyFailureKind::Transient
    );
}
#[test]
fn provider_fields_keep_authentication_and_embedded_quota_permanent_before_status_fallback() {
    for error in [
        json!({"code":401,"message":"server error"}),
        json!({"code":"403","message":"overloaded"}),
        json!({"type":"authentication_error","message":"500"}),
        json!({"type":"PermissionDeniedError","message":"overloaded"}),
        json!({"code":"permission_error","message":"overloaded"}),
        json!({"code":"AccessDenied","message":"overloaded"}),
        json!({"message":"Provider returned error","metadata":{"raw":"{\"error\":\"insufficient_quota\"}"}}),
        json!({"message":true}),
        json!(["overloaded"]),
    ] {
        assert_eq!(
            classify_provider_error(&json!({"error":error}), true),
            ReplyFailureKind::Permanent,
            "{error}"
        );
    }
    assert_eq!(
        classify_provider_error(&json!({"error":{"code":503,"message":"temporary"}}), false),
        ReplyFailureKind::Transient
    );
    assert_eq!(
        classify_provider_error(&json!({"message":"unknown"}), false),
        ReplyFailureKind::Permanent
    );
    assert_eq!(
        classify_provider_error(&json!({"message":"unknown"}), true),
        ReplyFailureKind::Transient
    );
    let text = "x".repeat(MAX_ERROR_BYTES + 1);
    assert!(!is_retryable_error(&text));
    assert_eq!(classify_text(&text, true), ReplyFailureKind::Permanent);
    assert_eq!(
        classify_provider_error(&json!({"message":text,"code":503}), true),
        ReplyFailureKind::Permanent
    );
}
#[test]
fn provider_error_events_retain_partial_fragments_without_echoing_provider_details() {
    for named in [false, true] {
        for (error, wanted) in [
            (
                json!({"code":"overloaded_error","message":"PRIVATE_PROVIDER_DETAIL"}),
                true,
            ),
            (
                json!({"code":"insufficient_quota","message":"503 PRIVATE_PROVIDER_DETAIL"}),
                false,
            ),
            (
                json!({"code":"invalid_api_key","message":"500 PRIVATE_PROVIDER_DETAIL"}),
                false,
            ),
            (json!({"message":"unknown PRIVATE_PROVIDER_DETAIL"}), false),
        ] {
            let before = json!({"choices":[{"index":0,"delta":{"content":"kept body","reasoning_content":"kept thinking","tool_calls":[{"index":0,"id":"never-execute","function":{"name":"echo","arguments":"{}"}}]},"finish_reason":null}]});
            let text = format!(
                "data: {before}\n\n{}data: {}\n\n",
                if named { "event: error\n" } else { "" },
                json!({"error":error})
            );
            let failure = parse_stream_with_failure(text.as_bytes(), &mut |_| Ok(())).unwrap_err();
            assert_eq!(
                failure.kind,
                StreamFailureKind::Provider { retryable: wanted }
            );
            assert_eq!(failure.partial.text, "kept body");
            assert_eq!(failure.partial.reasoning, "kept thinking");
            assert_eq!(failure.partial.calls[0].id, "never-execute");
            assert!(
                !failure
                    .error
                    .to_string()
                    .contains("PRIVATE_PROVIDER_DETAIL")
            );
        }
    }
}
#[test]
fn provider_context_consumer_and_malformed_protocol_keep_their_distinct_paths() {
    let body = format!(
        "event: error\ndata: {}\n\n",
        json!({"error":{"code":"context_length_exceeded","message":"503"}})
    );
    let failure = parse_stream_with_failure(body.as_bytes(), &mut |_| Ok(())).unwrap_err();
    assert_eq!(failure.kind, StreamFailureKind::ContextOverflow);
    assert!(
        failure
            .error
            .is::<local_agent_core::overflow::ContextOverflow>()
    );
    for body in ["data: {bad}\n\n", "data: {\"choices\":\"overloaded\"}\n\n"] {
        assert_eq!(
            parse_stream_with_failure(body.as_bytes(), &mut |_| Ok(()))
                .unwrap_err()
                .kind,
            StreamFailureKind::Protocol
        );
    }
    let body = format!(
        "data: {}\n\n",
        json!({"choices":[{"index":0,"delta":{"content":"body"},"finish_reason":null}]})
    );
    assert_eq!(
        parse_stream_with_failure(body.as_bytes(), &mut |_| local_agent_core::fail(
            "consumer stopped"
        ))
        .unwrap_err()
        .kind,
        StreamFailureKind::Consumer
    );
}
