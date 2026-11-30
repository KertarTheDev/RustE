//! Combined runtime/provider budgets, with bounded loopback replies only.
use super::*;
use local_agent_core::{
    Result,
    chat::ToolCall,
    harness::{
        AgentEvent, ContextMessage, Event, Executor, Journal, Limits, Prompts, RetryPolicy,
        RetryState, RunControl, Runtime,
    },
};

struct Memory {
    identity: Value,
    events: Vec<Event>,
    context: Vec<ContextMessage>,
}
impl Journal for Memory {
    fn identity(&self) -> &Value {
        &self.identity
    }
    fn context(&self) -> Result<Vec<ContextMessage>> {
        Ok(self.context.clone())
    }
    fn recover_pending(&mut self) -> Result<()> {
        Ok(())
    }
    fn tool_definitions(&self) -> Result<Vec<Value>> {
        Ok(vec![])
    }
    fn resolve_tool_call(&self, _: &ToolCall) -> Result<ToolCall> {
        panic!("fixture advertises no tools")
    }
    fn append(&mut self, event: Event) -> Result<()> {
        let id = format!("entry-{}", self.events.len());
        let projection = match &event {
            Event::User { text } => Some((json!({"role":"user","content":text}), Some(id.clone()))),
            Event::Assistant { message } => Some((message.wire(), None)),
            Event::ReplyFailed { .. } | Event::Interrupted { .. } => None,
            _ => panic!("unexpected event in small reply-only fixture"),
        };
        if let Some((wire, request_id)) = projection {
            self.context.push(ContextMessage {
                entry_id: id,
                wire,
                usage: None,
                request_id,
            });
        }
        self.events.push(event);
        Ok(())
    }
}
struct NoTools;
impl Executor for NoTools {
    fn execute(&mut self, _: &ToolCall, _: &mut dyn FnMut(Value) -> Result<()>) -> Result<Value> {
        panic!("fixture must never execute tools")
    }
}
struct Control;
impl RunControl for Control {
    fn next_messages(&mut self, _: bool) -> Result<Vec<String>> {
        Ok(vec![])
    }
    fn retry_policy(&mut self) -> Result<RetryPolicy> {
        Ok(RetryPolicy {
            enabled: true,
            max_retries: 3,
            base_delay_ms: 0,
            max_delay_ms: 0,
        })
    }
}
fn run_case(
    replies: Vec<Vec<u8>>,
    sdk_retries: u32,
    logical_limit: usize,
    physical_limit: u64,
    succeeded: bool,
    failed_replies: usize,
) {
    let expected_requests = replies.len();
    let server = Server::new(replies);
    let mut cfg = config(&server.url);
    cfg.retries = sdk_retries;
    cfg.request_limit = physical_limit;
    let mut client = Client::new(&cfg).unwrap();
    let mut journal = Memory {
        identity: client.identity(),
        events: vec![],
        context: vec![],
    };
    let limits = Limits {
        max_turns: logical_limit,
        context_window: 8192,
        max_output: 256,
    };
    let mut events = vec![];
    let result = Runtime {
        prompts: Prompts {
            system: "Reply to the fixture input",
            summary: "Summarize fixture history",
        },
        limits: &limits,
    }
    .run_with_control(
        &mut journal,
        Some("fixture input"),
        &mut client,
        &mut NoTools,
        &mut |event| {
            events.push(event);
            Ok(())
        },
        &mut Control,
    );
    assert_eq!(result.is_ok(), succeeded, "{result:?}");
    if let Ok(reply) = result {
        assert_eq!(reply.text, "finished fixture");
    }
    assert_eq!(client.requests(), expected_requests as u64);
    assert!(client.requests() <= physical_limit);
    assert_eq!(
        journal
            .events
            .iter()
            .filter(|e| matches!(e, Event::ReplyFailed { .. }))
            .count(),
        failed_replies
    );
    assert_eq!(
        journal
            .events
            .iter()
            .filter(|e| matches!(e, Event::Assistant { .. }))
            .count(),
        usize::from(succeeded)
    );
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(
                e,
                AgentEvent::Retry {
                    state: RetryState::Starting { .. },
                    ..
                }
            ))
            .count(),
        if succeeded { failed_replies } else { 0 }
    );
    let requests = server.finish();
    assert_eq!(requests.len(), expected_requests);
    for request in &requests {
        assert!(
            !request
                .headers
                .to_ascii_lowercase()
                .contains("authorization:")
        );
        assert_eq!(request.body, requests[0].body);
        assert_eq!(request.body["messages"].as_array().unwrap().len(), 2);
        assert_eq!(request.body["messages"][1]["content"], "fixture input");
        assert_eq!(request.body["tools"], json!([]));
    }
}
fn unavailable() -> Vec<u8> {
    response(
        503,
        "Retry-After: 0\r\n",
        br#"{"error":{"message":"overloaded"}}"#,
    )
}

#[test]
fn sdk_attempts_and_runtime_replies_keep_separate_finite_budgets() {
    // One logical reply may need two HTTP attempts without an agent retry.
    run_case(
        vec![unavailable(), finished("finished fixture")],
        1,
        1,
        2,
        true,
        0,
    );
    // Two logical replies can use four attempts; only the exhausted first
    // logical reply is visible as a runtime failed-reply checkpoint.
    run_case(
        vec![
            unavailable(),
            unavailable(),
            unavailable(),
            finished("finished fixture"),
        ],
        1,
        2,
        4,
        true,
        1,
    );
}

#[test]
fn failed_streams_stop_at_either_budget_and_retry_only_with_both_available() {
    let rejected = || {
        super::retry_cases::provider_error(
            json!({"type":"rate_limit_error","message":"overloaded"}),
            "Retry-After: 0\r\n",
        )
    };
    // Stream-body failures reach the runtime; SDK retries do not replay them.
    run_case(vec![rejected()], 1, 1, 4, false, 1);
    run_case(vec![rejected()], 1, 2, 1, false, 1);
    run_case(
        vec![rejected(), finished("finished fixture")],
        1,
        2,
        2,
        true,
        1,
    );
}
