//! Real local transport, scripted replies, disposable journals only.
use super::*;
use local_agent_core::chat::ReplyFailureKind;

pub(super) fn provider_error(error: Value, headers: &str) -> Vec<u8> {
    let partial = json!({"choices":[{"index":0,"delta":{"content":"kept failed body","reasoning_content":"kept failed thinking","tool_calls":[{"index":0,"id":"never-execute","function":{"name":"echo","arguments":"{}"}}]},"finish_reason":null}]});
    let body = format!(
        "data: {partial}\n\nevent: error\ndata: {}\n\n",
        json!({"error":error})
    );
    let mut bytes=format!("HTTP/1.1 200 Test\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n",body.len()).into_bytes();
    bytes.extend(body.as_bytes());
    bytes
}
#[test]
fn http_status_and_provider_fields_classify_without_retaining_private_diagnostics() {
    for (status, error, wanted) in [
        (
            408,
            json!({"message":"PRIVATE_DETAIL"}),
            ReplyFailureKind::Transient,
        ),
        (
            409,
            json!({"message":"PRIVATE_DETAIL"}),
            ReplyFailureKind::Transient,
        ),
        (
            429,
            json!({"type":"rate_limit_error","message":"PRIVATE_DETAIL"}),
            ReplyFailureKind::Transient,
        ),
        (
            501,
            json!({"message":"PRIVATE_DETAIL"}),
            ReplyFailureKind::Transient,
        ),
        (
            524,
            json!({"message":"PRIVATE_DETAIL"}),
            ReplyFailureKind::Transient,
        ),
        (
            400,
            json!({"code":"ResourceExhausted","message":"PRIVATE_DETAIL"}),
            ReplyFailureKind::Transient,
        ),
        (
            429,
            json!({"code":"insufficient_quota","message":"503 PRIVATE_DETAIL"}),
            ReplyFailureKind::Permanent,
        ),
        (
            503,
            json!({"message":"billing PRIVATE_DETAIL"}),
            ReplyFailureKind::Permanent,
        ),
        (
            503,
            json!({"message":"overloaded","metadata":{"raw":"insufficient_quota PRIVATE_DETAIL"}}),
            ReplyFailureKind::Permanent,
        ),
        (
            401,
            json!({"message":"overloaded PRIVATE_DETAIL"}),
            ReplyFailureKind::Permanent,
        ),
        (
            403,
            json!({"code":"context_length_exceeded","message":"PRIVATE_DETAIL"}),
            ReplyFailureKind::Permanent,
        ),
        (
            407,
            json!({"message":"503 PRIVATE_DETAIL"}),
            ReplyFailureKind::Permanent,
        ),
        (
            500,
            json!({"type":"authentication_error","message":"PRIVATE_DETAIL"}),
            ReplyFailureKind::Permanent,
        ),
        (
            400,
            json!({"message":"invalid request PRIVATE_DETAIL"}),
            ReplyFailureKind::Permanent,
        ),
    ] {
        let bytes = serde_json::to_vec(&json!({"error":error})).unwrap();
        let server = Server::new(vec![response(status, "", &bytes)]);
        let mut client = Client::new(&config(&server.url)).unwrap();
        let error = client.reply(&[], &[], &mut |_| Ok(())).unwrap_err();
        assert_eq!(
            error.downcast_ref::<TransportError>(),
            Some(&TransportError::HttpStatus(status))
        );
        assert!(!error.to_string().contains("PRIVATE_DETAIL"));
        let failure = client.take_reply_failure().unwrap();
        assert_eq!(failure.kind, wanted, "HTTP {status}");
        assert!(failure.partial.is_none());
        assert!(client.take_reply_failure().is_none());
        assert_eq!(client.requests(), 1);
        assert_eq!(server.finish().len(), 1);
    }
}
#[test]
fn sdk_retries_respect_small_hints_and_never_retry_quota_auth_or_server_refusal() {
    for status in [409, 429, 501, 503, 524] {
        let server = Server::new(vec![
            response(status, "Retry-After-ms: 25.01\r\n", b"busy"),
            finished("recovered"),
        ]);
        let mut cfg = config(&server.url);
        cfg.retries = 1;
        let mut client = Client::new(&cfg).unwrap();
        let start = Instant::now();
        assert_eq!(
            client.reply(&[], &[], &mut |_| Ok(())).unwrap().text,
            "recovered"
        );
        assert!(start.elapsed() >= Duration::from_millis(26));
        assert!(client.retry_delay_hint().is_none());
        assert!(client.take_reply_failure().is_none());
        assert_eq!(client.requests(), 2);
        let requests = server.finish();
        assert_eq!(requests[0].body, requests[1].body);
    }
    for (status, headers, body) in [
        (
            429,
            "Retry-After: 0\r\nX-Should-Retry: true\r\n",
            r#"{"error":{"code":"quota_exceeded","message":"503 provider returned error"}}"#,
        ),
        (
            500,
            "Retry-After: 0\r\n",
            r#"{"error":{"code":"QuotaExceededError","message":"503 provider returned error"}}"#,
        ),
        (
            429,
            "Retry-After: 0\r\n",
            r#"{"error":{"code":"insufficient_quota","message":"overloaded"}}"#,
        ),
        (503, "Retry-After: 0\r\nX-Should-Retry: false\r\n", "busy"),
        (
            401,
            "Retry-After: 0\r\nX-Should-Retry: true\r\n",
            "overloaded",
        ),
    ] {
        let server = Server::new(vec![response(status, headers, body.as_bytes())]);
        let mut cfg = config(&server.url);
        cfg.retries = 5;
        let mut client = Client::new(&cfg).unwrap();
        assert!(client.reply(&[], &[], &mut |_| Ok(())).is_err());
        assert_eq!(client.requests(), 1);
        assert_eq!(
            client.take_reply_failure().unwrap().kind,
            ReplyFailureKind::Permanent
        );
        assert_eq!(server.finish().len(), 1);
    }
}
#[test]
fn excessive_invalid_duplicate_and_incomplete_error_hints_never_trigger_an_early_sdk_retry() {
    for (headers, wanted, hint) in [
        (
            "Retry-After: 120\r\n",
            ReplyFailureKind::Transient,
            Some(Duration::from_secs(120)),
        ),
        (
            "Retry-After-ms: 60000.1\r\n",
            ReplyFailureKind::Transient,
            Some(Duration::from_millis(60001)),
        ),
        (
            "Retry-After: nonsense\r\n",
            ReplyFailureKind::Permanent,
            None,
        ),
        (
            "Retry-After: 0\r\nRetry-After: 60\r\n",
            ReplyFailureKind::Permanent,
            None,
        ),
    ] {
        let server = Server::new(vec![response(503, headers, b"busy")]);
        let mut cfg = config(&server.url);
        cfg.retries = 5;
        let mut client = Client::new(&cfg).unwrap();
        let start = Instant::now();
        assert!(client.reply(&[], &[], &mut |_| Ok(())).is_err());
        assert!(start.elapsed() < Duration::from_secs(1));
        assert_eq!(client.requests(), 1);
        assert_eq!(client.retry_delay_hint(), hint);
        assert_eq!(client.take_reply_failure().unwrap().kind, wanted);
        assert_eq!(server.finish().len(), 1);
    }
    for body in [
        b"{bad}".to_vec(),
        b"{\"error\":{},\"error\":{\"message\":\"overloaded\"}}".to_vec(),
        vec![b'x'; 65537],
    ] {
        let server = Server::new(vec![response(503, "Retry-After: 0\r\n", &body)]);
        let mut cfg = config(&server.url);
        cfg.retries = 5;
        let mut client = Client::new(&cfg).unwrap();
        assert!(client.reply(&[], &[], &mut |_| Ok(())).is_err());
        assert_eq!(client.requests(), 1);
        assert_eq!(
            client.take_reply_failure().unwrap().kind,
            ReplyFailureKind::Permanent
        );
        server.finish();
    }
}
#[test]
fn sse_provider_errors_retain_all_fragments_and_delays_without_a_transport_replay() {
    for (headers, code, wanted) in [
        (
            "Retry-After-ms: 25\r\n",
            "overloaded_error",
            ReplyFailureKind::Transient,
        ),
        ("", "insufficient_quota", ReplyFailureKind::Permanent),
        ("", "invalid_api_key", ReplyFailureKind::Permanent),
        (
            "Retry-After: invalid\r\n",
            "overloaded_error",
            ReplyFailureKind::Permanent,
        ),
        (
            "X-Should-Retry: false\r\n",
            "overloaded_error",
            ReplyFailureKind::Permanent,
        ),
    ] {
        let server = Server::new(vec![provider_error(
            json!({"code":code,"message":"PRIVATE_DETAIL"}),
            headers,
        )]);
        let mut cfg = config(&server.url);
        cfg.retries = 5;
        let mut client = Client::new(&cfg).unwrap();
        let error = client.reply(&[], &[], &mut |_| Ok(())).unwrap_err();
        assert!(!error.to_string().contains("PRIVATE_DETAIL"));
        let failure = client.take_reply_failure().unwrap();
        assert_eq!(failure.kind, wanted);
        let partial = failure.partial.unwrap();
        assert_eq!(partial.text, "kept failed body");
        assert_eq!(partial.reasoning, "kept failed thinking");
        assert_eq!(partial.calls[0].id, "never-execute");
        assert_eq!(client.requests(), 1);
        server.finish();
    }
}
#[test]
fn header_and_protocol_failures_have_fresh_metadata_without_reusing_prior_fragments() {
    let server = Server::delayed(vec![vec![(300, response(200, "", b"{}"))]]);
    let mut client = Client::new(&config(&server.url)).unwrap();
    client
        .set_http_idle_timeout(Some(Duration::from_millis(100)))
        .unwrap();
    assert!(client.reply(&[], &[], &mut |_| Ok(())).is_err());
    let failure = client.take_reply_failure().unwrap();
    assert_eq!(failure.kind, ReplyFailureKind::Transient);
    assert!(failure.partial.is_none());
    server.finish();
    let server = Server::new(vec![b"not HTTP\r\n\r\n".to_vec()]);
    let mut cfg = config(&server.url);
    cfg.retries = 5;
    let mut client = Client::new(&cfg).unwrap();
    assert!(client.reply(&[], &[], &mut |_| Ok(())).is_err());
    assert_eq!(
        client.take_reply_failure().unwrap().kind,
        ReplyFailureKind::Permanent
    );
    assert_eq!(client.requests(), 1);
    server.finish();
}

#[cfg(feature = "durable-example")]
#[test]
fn real_provider_retries_http_and_sse_after_durable_capture_without_reexecuting_a_completed_tool() {
    use local_agent_core::{
        Result,
        chat::ToolCall,
        file_journal::{Binding, FileJournal},
        harness::{
            AgentEvent, Event, Executor, Journal, Limits, RetryPolicy, RetryState, RunControl,
            Runtime,
        },
    };
    struct Control;
    impl RunControl for Control {
        fn next_messages(&mut self, _: bool) -> Result<Vec<String>> {
            Ok(vec![])
        }
        fn retry_policy(&mut self) -> Result<RetryPolicy> {
            Ok(RetryPolicy {
                enabled: true,
                base_delay_ms: 0,
                max_delay_ms: 100,
                ..Default::default()
            })
        }
    }
    struct Echo(usize);
    impl Executor for Echo {
        fn execute(
            &mut self,
            call: &ToolCall,
            _: &mut dyn FnMut(Value) -> Result<()>,
        ) -> Result<Value> {
            assert_eq!(call.id, "completed-once");
            self.0 += 1;
            Ok(json!({"executed_once":true}))
        }
    }
    let call = sse(
        json!({"choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"id":"completed-once","function":{"name":"echo","arguments":"{}"}}]},"finish_reason":"tool_calls"}]}),
    );
    let server = Server::new(vec![
        call,
        response(503, "Retry-After-ms: 20\r\n", b"busy"),
        provider_error(
            json!({"code":"overloaded_error","message":"PRIVATE_DETAIL"}),
            "",
        ),
        finished("final recovered answer"),
    ]);
    let cfg = config(&server.url);
    let mut client = Client::new(&cfg).unwrap();
    let binding = Binding {
        application: "provider-retry-fixture-v1".into(),
        identity: client.identity(),
        system_prompt: "Use only echo.".into(),
        summary_prompt: "Summarize prior results.".into(),
        tools: vec![
            json!({"type":"function","function":{"name":"echo","parameters":{"type":"object","additionalProperties":false}}}),
        ],
    };
    struct Temp(std::path::PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let temp = Temp(std::env::temp_dir().join(format!("provider-retry-{}", std::process::id())));
    std::fs::create_dir(&temp.0).unwrap();
    let path = temp.0.join("session.log");
    let mut journal = FileJournal::create(&path, &binding).unwrap();
    let mut echo = Echo(0);
    let limits = Limits {
        max_turns: 8,
        context_window: 8192,
        max_output: 256,
    };
    let mut scheduled = vec![];
    let answer = Runtime {
        prompts: binding.prompts(),
        limits: &limits,
    }
    .run_with_control(
        &mut journal,
        Some("exact original objective"),
        &mut client,
        &mut echo,
        &mut |event| {
            if let AgentEvent::Retry {
                state: RetryState::Scheduled { delay_ms, .. },
                ..
            } = event
            {
                scheduled.push(delay_ms);
            }
            Ok(())
        },
        &mut Control,
    )
    .unwrap();
    assert_eq!(answer.text, "final recovered answer");
    assert_eq!(echo.0, 1);
    assert_eq!(client.requests(), 4);
    assert_eq!(scheduled, vec![20, 0]);
    let failures = journal
        .entries()
        .filter_map(|e| {
            if let Event::ReplyFailed {
                attempt, failure, ..
            } = &e.event
            {
                Some((*attempt, failure.clone()))
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(failures.len(), 2);
    assert_eq!(failures[0].0, 1);
    assert!(failures[0].1.partial.is_none());
    assert_eq!(failures[1].0, 2);
    assert_eq!(
        failures[1].1.partial.as_ref().unwrap().text,
        "kept failed body"
    );
    assert!(
        failures
            .iter()
            .all(|(_, f)| f.kind == ReplyFailureKind::Transient)
    );
    assert!(
        !serde_json::to_string(
            &journal
                .context()
                .unwrap()
                .into_iter()
                .map(|m| m.wire)
                .collect::<Vec<_>>()
        )
        .unwrap()
        .contains("kept failed")
    );
    drop(journal);
    let bytes = std::fs::read(&path).unwrap();
    let journal = FileJournal::open(&path, &binding).unwrap();
    assert_eq!(journal.entries().count(), 7);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let requests = server.finish();
    assert_eq!(requests[1].body, requests[2].body);
    assert_eq!(requests[2].body, requests[3].body);
}
