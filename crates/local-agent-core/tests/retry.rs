//! Deterministic retry orchestration; scripted failures are not model accuracy.
use local_agent_core::{
    Result,
    chat::{Assistant, Delta, Finish, ReplyFailure, ReplyFailureKind, ToolCall, Usage},
    fail,
    harness::{
        AgentEvent, ContextMessage, Event, Executor, Journal, Limits, Model, Prompts, ReplyPurpose,
        RetryPolicy, RetryState, RunControl, Runtime,
    },
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
    time::{Duration, Instant},
};
fn answer(text: &str, calls: Vec<ToolCall>) -> Assistant {
    Assistant {
        text: text.into(),
        reasoning: String::new(),
        reasoning_field: None,
        reasoning_details: vec![],
        finish: if calls.is_empty() {
            Finish::Stop
        } else {
            Finish::ToolCalls
        },
        calls,
        usage: Usage::default(),
        response_model: None,
    }
}
fn identity() -> Value {
    json!({"model":"scripted-retry"})
}
fn failure(kind: ReplyFailureKind) -> ReplyFailure {
    let mut message = answer(
        "rejected partial",
        vec![ToolCall {
            id: "never-execute".into(),
            name: "echo".into(),
            arguments: "{}".into(),
        }],
    );
    message.reasoning = "kept thinking".into();
    ReplyFailure {
        kind,
        partial: Some(message.into()),
    }
}
#[derive(Default)]
struct Memory {
    events: Vec<Event>,
    context: Vec<ContextMessage>,
    fail_checkpoint: bool,
    trace: Rc<RefCell<Vec<String>>>,
}
impl Journal for Memory {
    fn identity(&self) -> &Value {
        static ID: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
        ID.get_or_init(identity)
    }
    fn context(&self) -> Result<Vec<ContextMessage>> {
        Ok(self.context.clone())
    }
    fn recover_pending(&mut self) -> Result<()> {
        Ok(())
    }
    fn tool_definitions(&self) -> Result<Vec<Value>> {
        Ok(vec![
            json!({"type":"function","function":{"name":"echo","parameters":{"type":"object"}}}),
        ])
    }
    fn resolve_tool_call(&self, c: &ToolCall) -> Result<ToolCall> {
        Ok(c.clone())
    }
    fn append(&mut self, event: Event) -> Result<()> {
        if matches!(event, Event::ReplyFailed { .. }) {
            if self.fail_checkpoint {
                return fail("checkpoint failed");
            }
            self.trace.borrow_mut().push("committed failure".into());
        }
        let id = format!("entry-{}", self.events.len());
        let projection = match &event {
            Event::User { text } => Some((json!({"role":"user","content":text}), Some(id.clone()))),
            Event::Assistant { message } => Some((message.wire(), None)),
            Event::ToolResult {
                call_id, result, ..
            } => Some((
                json!({"role":"tool","tool_call_id":call_id,"content":result.to_string()}),
                None,
            )),
            Event::Compaction {
                summary,
                first_kept,
                request,
                ..
            } => {
                let at = if first_kept.is_empty() {
                    self.context.len()
                } else {
                    self.context
                        .iter()
                        .position(|m| m.entry_id == *first_kept)
                        .ok_or("Unknown retained entry")?
                };
                let retained = request.as_ref().map(|id| {
                    self.context
                        .iter()
                        .find(|m| m.request_id.as_ref() == Some(id))
                        .unwrap()
                        .clone()
                });
                let mut future = vec![ContextMessage {
                    entry_id: id.clone(),
                    wire: local_agent_core::harness::summary_wire(summary, retained.is_some()),
                    usage: None,
                    request_id: None,
                }];
                if let Some(retained) = retained {
                    future.push(retained);
                }
                future.extend_from_slice(&self.context[at..]);
                self.context = future;
                None
            }
            _ => None,
        };
        if let Some((wire, request_id)) = projection {
            self.context.push(ContextMessage {
                entry_id: id,
                wire,
                request_id,
                usage: None,
            });
        }
        self.events.push(event);
        Ok(())
    }
}
enum Reply {
    Ok(Box<Assistant>),
    Fail(ReplyFailureKind),
    Context,
}
impl Reply {
    fn success(answer: Assistant) -> Self {
        Self::Ok(Box::new(answer))
    }
}
struct Script {
    replies: VecDeque<Reply>,
    requests: Vec<Vec<Value>>,
    pending: Option<ReplyFailure>,
    trace: Rc<RefCell<Vec<String>>>,
    cancelled: Rc<Cell<bool>>,
    hint: Option<Duration>,
}
impl Script {
    fn new(replies: Vec<Reply>, trace: Rc<RefCell<Vec<String>>>) -> Self {
        Self {
            replies: replies.into(),
            requests: vec![],
            pending: None,
            trace,
            cancelled: Rc::new(Cell::new(false)),
            hint: None,
        }
    }
}
impl Model for Script {
    fn identity(&self) -> Value {
        identity()
    }
    fn check(&self) -> Result<()> {
        if self.cancelled.get() {
            fail("cancelled backoff")
        } else {
            Ok(())
        }
    }
    fn take_reply_failure(&mut self) -> Option<ReplyFailure> {
        self.pending.take()
    }
    fn retry_delay_hint(&self) -> Option<Duration> {
        self.hint
    }
    fn reply(
        &mut self,
        messages: &[Value],
        _: &[Value],
        emit: &mut dyn FnMut(Delta) -> Result<()>,
    ) -> Result<Assistant> {
        self.requests.push(messages.to_vec());
        self.trace.borrow_mut().push("request".into());
        match self.replies.pop_front().expect("unexpected request") {
            Reply::Ok(answer) => {
                emit(Delta::Text(answer.text.clone()))?;
                Ok(*answer)
            }
            Reply::Fail(kind) => {
                emit(Delta::Text("rejected partial".into()))?;
                self.pending = Some(failure(kind));
                fail("scripted failure")
            }
            Reply::Context => {
                self.pending = Some(failure(ReplyFailureKind::Transient));
                Err(local_agent_core::overflow::ContextOverflow.into())
            }
        }
    }
}
struct Control(Rc<Cell<RetryPolicy>>);
impl RunControl for Control {
    fn next_messages(&mut self, _: bool) -> Result<Vec<String>> {
        Ok(vec![])
    }
    fn automatic_compaction(&mut self) -> Result<bool> {
        Ok(false)
    }
    fn retry_policy(&mut self) -> Result<RetryPolicy> {
        Ok(self.0.get())
    }
}
struct AutoControl(Control);
impl RunControl for AutoControl {
    fn next_messages(&mut self, _: bool) -> Result<Vec<String>> {
        Ok(vec![])
    }
    fn retry_policy(&mut self) -> Result<RetryPolicy> {
        self.0.retry_policy()
    }
}
fn policy() -> Rc<Cell<RetryPolicy>> {
    Rc::new(Cell::new(RetryPolicy {
        enabled: true,
        max_retries: 3,
        base_delay_ms: 0,
        max_delay_ms: 60_000,
    }))
}
struct Echo(usize);
impl Executor for Echo {
    fn execute(&mut self, c: &ToolCall, _: &mut dyn FnMut(Value) -> Result<()>) -> Result<Value> {
        assert_eq!(c.id, "executed-once");
        self.0 += 1;
        Ok(json!({"done":true}))
    }
}
fn limits() -> Limits {
    Limits {
        max_turns: 8,
        context_window: 32768,
        max_output: 128,
    }
}
fn runtime(limits: &Limits) -> Runtime<'_> {
    Runtime {
        prompts: Prompts {
            system: "Use only registered echo tools.",
            summary: "Summarize historical context.",
        },
        limits,
    }
}
#[test]
fn retries_only_the_failed_reply_after_its_commit_without_reexecuting_tools_or_adding_users() {
    let mut journal = Memory::default();
    let trace = journal.trace.clone();
    let mut model = Script::new(
        vec![
            Reply::success(answer(
                "before tool",
                vec![ToolCall {
                    id: "executed-once".into(),
                    name: "echo".into(),
                    arguments: "{}".into(),
                }],
            )),
            Reply::Fail(ReplyFailureKind::Transient),
            Reply::success(answer("recovered", vec![])),
        ],
        trace.clone(),
    );
    let mut executor = Echo(0);
    let mut events = vec![];
    let reply = runtime(&limits())
        .run_with_control(
            &mut journal,
            Some("exact original objective"),
            &mut model,
            &mut executor,
            &mut |event| {
                if matches!(
                    event,
                    AgentEvent::Retry {
                        state: RetryState::Scheduled { .. },
                        ..
                    }
                ) {
                    trace.borrow_mut().push("scheduled".into());
                }
                events.push(event);
                Ok(())
            },
            &mut Control(policy()),
        )
        .unwrap();
    assert_eq!(reply.text, "recovered");
    assert_eq!(executor.0, 1);
    assert_eq!(model.requests.len(), 3);
    assert_eq!(model.requests[1], model.requests[2]);
    assert!(
        !serde_json::to_string(&model.requests[2])
            .unwrap()
            .contains("rejected partial")
    );
    assert_eq!(
        journal
            .events
            .iter()
            .filter(|e| matches!(e, Event::User { .. }))
            .count(),
        1
    );
    assert!(matches!(
        journal
            .events
            .iter()
            .find(|e| matches!(e, Event::ReplyFailed { .. })),
        Some(Event::ReplyFailed { attempt: 1, .. })
    ));
    assert_eq!(
        &*trace.borrow(),
        &[
            "request",
            "request",
            "committed failure",
            "scheduled",
            "request"
        ]
    );
    assert!(events.iter().any(|e| matches!(
        e,
        AgentEvent::Retry {
            state: RetryState::Finished {
                retries: 1,
                success: true
            },
            ..
        }
    )));
}
#[test]
fn retry_count_and_request_budget_are_independent_and_attempt_numbers_remain_durable() {
    for (max_turns, max_retries, wanted) in [(8, 2, 3), (2, 10, 2), (1, 10, 1), (8, 0, 1)] {
        let mut journal = Memory::default();
        let mut model = Script::new(
            (0..wanted)
                .map(|_| Reply::Fail(ReplyFailureKind::Transient))
                .collect(),
            journal.trace.clone(),
        );
        let p = policy();
        p.set(RetryPolicy {
            max_retries,
            ..p.get()
        });
        let limits = Limits {
            max_turns,
            ..limits()
        };
        assert!(
            runtime(&limits)
                .run_with_control(
                    &mut journal,
                    Some("preserve request"),
                    &mut model,
                    &mut Echo(0),
                    &mut |_| Ok(()),
                    &mut Control(p)
                )
                .is_err()
        );
        assert_eq!(model.requests.len(), wanted);
        let attempts = journal
            .events
            .iter()
            .filter_map(|event| {
                if let Event::ReplyFailed { attempt, .. } = event {
                    Some(*attempt)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(attempts, (1..=wanted as u32).collect::<Vec<_>>());
    }
}
#[test]
fn permanent_context_consumer_and_cancelled_failures_do_not_enter_backoff() {
    for reply in [
        Reply::Fail(ReplyFailureKind::Permanent),
        Reply::Fail(ReplyFailureKind::Consumer),
        Reply::Fail(ReplyFailureKind::Cancelled),
        Reply::Context,
    ] {
        let mut journal = Memory::default();
        let mut model = Script::new(vec![reply], journal.trace.clone());
        let mut events = vec![];
        assert!(
            runtime(&limits())
                .run_with_control(
                    &mut journal,
                    Some("do not retry this"),
                    &mut model,
                    &mut Echo(0),
                    &mut |e| {
                        events.push(e);
                        Ok(())
                    },
                    &mut Control(policy())
                )
                .is_err()
        );
        assert_eq!(model.requests.len(), 1);
        assert!(!events.iter().any(|e| matches!(e, AgentEvent::Retry { .. })));
    }
}
#[test]
fn checkpoint_failure_prevents_a_retry_and_retains_the_original_human_message() {
    let mut journal = Memory {
        fail_checkpoint: true,
        ..Default::default()
    };
    let mut model = Script::new(
        vec![Reply::Fail(ReplyFailureKind::Transient)],
        journal.trace.clone(),
    );
    let mut events = vec![];
    let error = runtime(&limits())
        .run_with_control(
            &mut journal,
            Some("kept objective"),
            &mut model,
            &mut Echo(0),
            &mut |e| {
                events.push(e);
                Ok(())
            },
            &mut Control(policy()),
        )
        .unwrap_err();
    assert_eq!(error.to_string(), "checkpoint failed");
    assert_eq!(model.requests.len(), 1);
    assert!(!events.iter().any(|e| matches!(e, AgentEvent::Retry { .. })));
    assert!(matches!(&journal.events[0],Event::User{text} if text=="kept objective"));
}
#[test]
fn cancellation_and_live_disabling_interrupt_backoff_before_another_request() {
    for cancel in [false, true] {
        let mut journal = Memory::default();
        let mut model = Script::new(
            vec![Reply::Fail(ReplyFailureKind::Transient)],
            journal.trace.clone(),
        );
        let p = policy();
        p.set(RetryPolicy {
            base_delay_ms: 10_000,
            ..p.get()
        });
        let flag = model.cancelled.clone();
        let change = p.clone();
        let started = Instant::now();
        assert!(
            runtime(&limits())
                .run_with_control(
                    &mut journal,
                    Some("keep queued input separate"),
                    &mut model,
                    &mut Echo(0),
                    &mut |event| {
                        if matches!(
                            event,
                            AgentEvent::Retry {
                                state: RetryState::Scheduled { .. },
                                ..
                            }
                        ) {
                            if cancel {
                                flag.set(true)
                            } else {
                                change.set(RetryPolicy {
                                    enabled: false,
                                    ..change.get()
                                })
                            }
                        }
                        Ok(())
                    },
                    &mut Control(p)
                )
                .is_err()
        );
        assert_eq!(model.requests.len(), 1);
        assert!(started.elapsed() < Duration::from_secs(1));
        assert!(
            journal
                .events
                .iter()
                .any(|e| matches!(e, Event::ReplyFailed { .. }))
        );
    }
}
#[test]
fn disabling_or_lowering_the_budget_at_the_start_callback_prevents_another_request() {
    for disable in [true, false] {
        let mut journal = Memory::default();
        let mut model = Script::new(
            vec![Reply::Fail(ReplyFailureKind::Transient)],
            journal.trace.clone(),
        );
        let p = policy();
        let change = p.clone();
        let mut events = vec![];
        let error = runtime(&limits())
            .run_with_control(
                &mut journal,
                Some("Preserve the original request"),
                &mut model,
                &mut Echo(0),
                &mut |event| {
                    if matches!(
                        event,
                        AgentEvent::Retry {
                            state: RetryState::Starting { .. },
                            ..
                        }
                    ) {
                        change.set(if disable {
                            RetryPolicy {
                                enabled: false,
                                ..change.get()
                            }
                        } else {
                            RetryPolicy {
                                max_retries: 0,
                                ..change.get()
                            }
                        });
                    }
                    events.push(event);
                    Ok(())
                },
                &mut Control(p),
            )
            .unwrap_err();
        assert_eq!(error.to_string(), "scripted failure");
        assert_eq!(model.requests.len(), 1);
        assert!(events.iter().any(|e| matches!(
            e,
            AgentEvent::Retry {
                state: RetryState::Finished {
                    retries: 1,
                    success: false
                },
                ..
            }
        )));
        assert_eq!(
            journal
                .events
                .iter()
                .filter(|e| matches!(e, Event::ReplyFailed { attempt: 1, .. }))
                .count(),
            1
        );
    }
}
#[test]
fn provider_delay_is_respected_and_a_delay_above_the_cap_stops_without_an_early_retry() {
    for (hint, cap, wanted) in [(20, 100, 2), (200, 100, 1)] {
        let mut journal = Memory::default();
        let mut model = Script::new(
            vec![
                Reply::Fail(ReplyFailureKind::Transient),
                Reply::success(answer("done", vec![])),
            ],
            journal.trace.clone(),
        );
        model.hint = Some(Duration::from_millis(hint));
        let p = policy();
        p.set(RetryPolicy {
            max_delay_ms: cap,
            ..p.get()
        });
        let start = Instant::now();
        let result = runtime(&limits()).run_with_control(
            &mut journal,
            Some("original"),
            &mut model,
            &mut Echo(0),
            &mut |_| Ok(()),
            &mut Control(p),
        );
        assert_eq!(result.is_ok(), wanted == 2);
        assert_eq!(model.requests.len(), wanted);
        if wanted == 2 {
            assert!(start.elapsed() >= Duration::from_millis(hint));
        }
    }
}
#[test]
fn default_policy_is_disabled_and_invalid_policy_is_refused_before_history_changes() {
    assert!(!RetryPolicy::default().enabled);
    for invalid in [
        RetryPolicy {
            enabled: true,
            max_retries: 11,
            ..Default::default()
        },
        RetryPolicy {
            base_delay_ms: 86_400_001,
            ..Default::default()
        },
    ] {
        let mut journal = Memory::default();
        let mut model = Script::new(vec![], journal.trace.clone());
        assert!(
            runtime(&limits())
                .run_with_control(
                    &mut journal,
                    Some("not admitted"),
                    &mut model,
                    &mut Echo(0),
                    &mut |_| Ok(()),
                    &mut Control(Rc::new(Cell::new(invalid)))
                )
                .is_err()
        );
        assert!(journal.events.is_empty() && model.requests.is_empty());
    }
}
#[test]
fn manual_summary_retries_the_same_chunk_before_committing_one_compaction() {
    let mut journal = Memory::default();
    journal
        .append(Event::User {
            text: "historical constraints ".repeat(300),
        })
        .unwrap();
    journal
        .append(Event::Assistant {
            message: answer("completed prior outcome", vec![]),
        })
        .unwrap();
    journal
        .append(Event::User {
            text: "latest objective".into(),
        })
        .unwrap();
    let before = journal.events.len();
    let mut model = Script::new(
        vec![
            Reply::Fail(ReplyFailureKind::Transient),
            Reply::success(answer("short historical summary", vec![])),
        ],
        journal.trace.clone(),
    );
    runtime(&limits())
        .compact_with_control(
            &mut journal,
            &mut model,
            None,
            &mut |_| Ok(()),
            &mut Control(policy()),
        )
        .unwrap();
    assert_eq!(model.requests[0], model.requests[1]);
    assert_eq!(journal.events.len(), before + 2);
    assert!(matches!(
        &journal.events[before],
        Event::ReplyFailed {
            purpose: ReplyPurpose::Summary,
            attempt: 1,
            ..
        }
    ));
    assert!(matches!(
        journal.events.last(),
        Some(Event::Compaction { .. })
    ));
}

#[test]
fn context_recovery_uses_summary_retry_policy_without_repeating_the_rejected_assistant_exchange() {
    let mut journal = Memory::default();
    journal
        .append(Event::User {
            text: "historical constraints ".repeat(60),
        })
        .unwrap();
    journal
        .append(Event::Assistant {
            message: answer("prior completed result", vec![]),
        })
        .unwrap();
    journal
        .append(Event::User {
            text: "Exact latest objective 界".into(),
        })
        .unwrap();
    let mut model = Script::new(
        vec![
            Reply::Context,
            Reply::Fail(ReplyFailureKind::Transient),
            Reply::success(answer("Historical work completed.", vec![])),
            Reply::success(answer("final outcome", vec![])),
        ],
        journal.trace.clone(),
    );
    let result = runtime(&limits())
        .run_with_control(
            &mut journal,
            None,
            &mut model,
            &mut Echo(0),
            &mut |_| Ok(()),
            &mut AutoControl(Control(policy())),
        )
        .unwrap();
    assert_eq!(result.text, "final outcome");
    assert_eq!(model.requests.len(), 4);
    assert_eq!(model.requests[1], model.requests[2]);
    assert_ne!(model.requests[0], model.requests[3]);
    assert_eq!(
        model.requests[3]
            .iter()
            .filter(|m| m["role"] == "user" && m["content"] == "Exact latest objective 界")
            .count(),
        1
    );
    assert_eq!(
        journal
            .events
            .iter()
            .filter(|e| matches!(e, Event::Compaction { .. }))
            .count(),
        1
    );
    assert_eq!(
        journal
            .events
            .iter()
            .filter(|e| matches!(e, Event::User { .. }))
            .count(),
        2
    );
    let purposes = journal
        .events
        .iter()
        .filter_map(|e| {
            if let Event::ReplyFailed { purpose, .. } = e {
                Some(*purpose)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(
        purposes,
        vec![ReplyPurpose::Assistant, ReplyPurpose::Summary]
    );
}

#[test]
fn backoff_and_callbacks_match_authenticated_pi_with_preclassified_scripted_failures() {
    let reference: Value =
        serde_json::from_str(include_str!("fixtures/pi_retry_reference.json")).unwrap();
    let defaults = RetryPolicy::default();
    assert_eq!(defaults.max_retries, reference["defaults"]["max_retries"]);
    assert_eq!(
        defaults.base_delay_ms,
        reference["defaults"]["base_delay_ms"]
    );
    assert_eq!(defaults.max_delay_ms, reference["defaults"]["max_delay_ms"]);
    for case in reference["delays"].as_array().unwrap() {
        let policy = RetryPolicy {
            base_delay_ms: case["base_delay_ms"].as_u64().unwrap() as u32,
            max_delay_ms: case["max_delay_ms"].as_u64().unwrap() as u32,
            ..defaults
        };
        assert_eq!(
            u64::from(policy.delay_ms(case["retry"].as_u64().unwrap() as u32)),
            case["delay_ms"].as_u64().unwrap()
        );
    }
    for scenario in reference["scenarios"].as_array().unwrap() {
        let name = scenario["name"].as_str().unwrap();
        let wanted = scenario["calls"].as_u64().unwrap() as usize;
        let kind = if matches!(name, "quota" | "permanent") {
            ReplyFailureKind::Permanent
        } else {
            ReplyFailureKind::Transient
        };
        let replies = (0..wanted)
            .map(|index| {
                if name == "recover" && index == 1 {
                    Reply::success(answer("done", vec![]))
                } else {
                    Reply::Fail(kind)
                }
            })
            .collect();
        let mut journal = Memory::default();
        let mut model = Script::new(replies, journal.trace.clone());
        let p = policy();
        p.set(RetryPolicy {
            enabled: name != "disabled",
            max_retries: 2,
            ..p.get()
        });
        let cancel = model.cancelled.clone();
        let mut events = vec![];
        let result = runtime(&limits()).run_with_control(&mut journal,Some("Pi callback comparison"),&mut model,&mut Echo(0),&mut |event| {
            if let AgentEvent::Retry{state,..}=event {
                events.push(match state {
                    RetryState::Scheduled{retry,max_retries,delay_ms}=>{
                        if name=="cancel" {cancel.set(true);}
                        json!({"state":"scheduled","attempt":retry,"max_attempts":max_retries,"delay_ms":delay_ms})
                    },
                    RetryState::Starting{..}=>json!({"state":"starting"}),
                    RetryState::Finished{retries,success}=>json!({"state":"finished","attempt":retries,"success":success}),
                });
            }
            Ok(())
        },&mut Control(p));
        assert_eq!(model.requests.len(), wanted, "{name}");
        assert_eq!(json!(events), scenario["events"], "{name}");
        assert_eq!(result.is_ok(), scenario["stop_reason"] == "stop", "{name}");
    }
}
