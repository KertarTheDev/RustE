//! A different application using an in-memory journal and pure echo tool.
//! This fixture is deliberately volatile; it is not a durable storage backend.
use crate::api::{
    Result,
    chat::{Assistant, Delta, Finish, ToolCall, Usage},
    fail,
    harness::{self, ContextMessage, Event, Executor, Journal, Limits, Model, Prompts, Runtime},
};
use serde_json::{Value, json};
use std::{cell::RefCell, collections::VecDeque, rc::Rc};
#[path = "control_cases.rs"]
mod control_cases;

fn manual_history(journal: &mut Memory, finished: bool) {
    journal
        .append(Event::User {
            text: "old request ".repeat(300),
        })
        .unwrap();
    let mut old = answer(vec![], Finish::Stop);
    old.text = "completed old outcome ".repeat(150);
    journal.append(Event::Assistant { message: old }).unwrap();
    journal
        .append(Event::User {
            text: "Keep the exact latest request 界".into(),
        })
        .unwrap();
    if finished {
        let mut final_reply = answer(vec![], Finish::Stop);
        final_reply.text = "Latest request is complete.".into();
        journal
            .append(Event::Assistant {
                message: final_reply,
            })
            .unwrap();
    } else {
        journal
            .append(Event::Assistant {
                message: answer(vec![call("echo", r#"{"text":"done"}"#)], Finish::ToolCalls),
            })
            .unwrap();
        journal
            .append(Event::ToolStarted {
                call_id: "call-1".into(),
            })
            .unwrap();
        journal
            .append(Event::ToolResult {
                call_id: "call-1".into(),
                name: "echo".into(),
                result: json!({"echo":"done"}),
                is_error: false,
            })
            .unwrap();
    }
}

fn manual_runtime(limits: &Limits) -> Runtime<'_> {
    Runtime {
        prompts: Prompts {
            system: SYSTEM,
            summary: SUMMARY,
        },
        limits,
    }
}

struct UsageSummarizer {
    reports: Vec<Usage>,
    mode: &'static str,
    cancelled: bool,
}
impl Model for UsageSummarizer {
    fn identity(&self) -> Value {
        json!("fixture-model")
    }
    fn check(&self) -> Result<()> {
        if self.cancelled {
            fail("Fixture cancellation")
        } else {
            Ok(())
        }
    }
    fn reply(
        &mut self,
        messages: &[Value],
        tools: &[Value],
        _: &mut dyn FnMut(Delta) -> Result<()>,
    ) -> Result<Assistant> {
        assert!(tools.is_empty());
        assert_eq!(messages[0]["content"], SUMMARY);
        if self.mode == "interrupted" && self.reports.len() == 1 {
            return fail("Fixture summary interruption");
        }
        let index = self.reports.len() as u64;
        let usage = Usage {
            input: 100 + index,
            output: 10 + index,
            cached: index,
            reported: match index % 3 {
                0 => Some(true),
                1 => Some(false),
                _ => None,
            },
            ..Usage::default()
        };
        let mut response = answer(vec![], Finish::Stop);
        response.text = "Historical echo operations completed.".into();
        response.usage = usage.clone();
        self.reports.push(usage);
        if self.reports.len() == 2 {
            if self.mode == "invalid" {
                response.finish = Finish::Length;
            }
            self.cancelled = self.mode == "cancelled";
        }
        Ok(response)
    }
}

#[test]
fn compaction_keeps_usage_order_and_invalid_summaries_preserve_failure_without_compaction() {
    for mode in ["complete", "interrupted", "invalid", "cancelled"] {
        let mut journal = Memory::new();
        for _ in 0..6 {
            journal
                .append(Event::User {
                    text: "Historical echo constraints. ".repeat(300),
                })
                .unwrap();
            journal
                .append(Event::Assistant {
                    message: answer(vec![], Finish::Stop),
                })
                .unwrap();
        }
        manual_history(&mut journal, true);
        let before = serde_json::to_value(&journal.events).unwrap();
        let mut model = UsageSummarizer {
            reports: vec![],
            mode,
            cancelled: false,
        };
        let result =
            manual_runtime(&limits()).compact(&mut journal, &mut model, None, &mut |_| Ok(()));
        assert_eq!(result.is_ok(), mode == "complete", "{mode}: {result:?}");
        assert_eq!(
            serde_json::to_value(&journal.events[..before.as_array().unwrap().len()]).unwrap(),
            before
        );
        if mode == "complete" {
            assert!(model.reports.len() > 2);
            let Event::Compaction {
                usage: Some(usage), ..
            } = journal.events.last().unwrap()
            else {
                panic!("Missing summary usage")
            };
            assert_eq!(usage, &model.reports);
            assert_eq!(journal.events.len(), before.as_array().unwrap().len() + 1);
        } else if mode == "invalid" {
            assert_eq!(journal.events.len(), before.as_array().unwrap().len() + 1);
            assert!(matches!(
                journal.events.last(),
                Some(Event::ReplyFailed {
                    purpose: harness::ReplyPurpose::Summary,
                    ..
                })
            ));
            assert!(
                !journal.events[before.as_array().unwrap().len()..]
                    .iter()
                    .any(|event| matches!(event, Event::Compaction { .. }))
            );
        } else {
            assert_eq!(serde_json::to_value(&journal.events).unwrap(), before);
        }
        assert!(journal.trace.borrow().is_empty());
    }
}

#[test]
fn manual_compaction_retains_completed_turn_and_exact_request_without_running_tools() {
    let mut journal = Memory::new();
    manual_history(&mut journal, true);
    let before = format!("{:?}", journal.events);
    let original_len = journal.events.len();
    let latest = journal.projection[2].clone();
    let final_reply = journal.projection[3].wire.clone();
    let mut model = Script::default();
    let limits = limits();
    let stats = manual_runtime(&limits)
        .compact(
            &mut journal,
            &mut model,
            Some("Preserve completed echo outcomes"),
            &mut |_| Ok(()),
        )
        .unwrap();
    assert!(stats.estimated_tokens_after < stats.estimated_tokens_before);
    assert_eq!(journal.events.len(), original_len + 1);
    assert_eq!(format!("{:?}", &journal.events[..original_len]), before);
    assert_eq!(journal.projection.last().unwrap().wire, final_reply);
    assert!(
        journal
            .projection
            .iter()
            .any(|m| m.wire == latest.wire && m.request_id == latest.request_id)
    );
    assert_eq!(model.requests.len(), 1);
    assert!(model.requests[0].1.is_empty());
    assert_eq!(model.requests[0].0[0]["content"], SUMMARY);
    assert!(
        model.requests[0].0[1]
            .to_string()
            .contains("Preserve completed echo outcomes")
    );
    let mut executor = Echo {
        trace: journal.trace.clone(),
    };
    assert!(
        manual_runtime(&limits)
            .run(&mut journal, None, &mut model, &mut executor, &mut |_| Ok(
                ()
            ))
            .unwrap_err()
            .to_string()
            .contains("turn is complete")
    );
    assert_eq!(model.requests.len(), 1);
    assert!(journal.trace.borrow().is_empty());
}

#[test]
fn manual_compaction_keeps_unfinished_request_and_complete_tool_result_pair() {
    let mut journal = Memory::new();
    manual_history(&mut journal, false);
    let latest = journal.projection[2].clone();
    let pair = journal.projection[3..]
        .iter()
        .map(|m| m.wire.clone())
        .collect::<Vec<_>>();
    let trace = journal.trace.borrow().clone();
    let mut model = Script::default();
    manual_runtime(&limits())
        .compact(&mut journal, &mut model, None, &mut |_| Ok(()))
        .unwrap();
    assert_eq!(
        journal.projection[journal.projection.len() - 2..]
            .iter()
            .map(|m| m.wire.clone())
            .collect::<Vec<_>>(),
        pair
    );
    assert!(
        journal
            .projection
            .iter()
            .any(|m| m.wire == latest.wire && m.request_id == latest.request_id)
    );
    assert_eq!(*journal.trace.borrow(), trace);
    assert_eq!(model.requests.len(), 1);
    assert!(model.requests[0].1.is_empty());
}

#[test]
fn invalid_manual_summary_never_replaces_original_context_or_history() {
    let mut blank = answer(vec![], Finish::Stop);
    blank.text.clear();
    for reply in [
        answer(vec![], Finish::Length),
        answer(vec![call("echo", "{}")], Finish::ToolCalls),
        blank,
    ] {
        let mut journal = Memory::new();
        manual_history(&mut journal, true);
        let before = format!("{:?}", journal.events);
        let context = format!("{:?}", journal.projection);
        let mut model = Script {
            replies: [reply].into(),
            ..Default::default()
        };
        let limits = limits();
        let runtime = Runtime {
            prompts: Prompts {
                system: SYSTEM,
                summary: "Return the scripted invalid summary",
            },
            limits: &limits,
        };
        assert!(
            runtime
                .compact(&mut journal, &mut model, None, &mut |_| Ok(()))
                .is_err()
        );
        assert_eq!(
            format!("{:?}", &journal.events[..journal.events.len() - 1]),
            before
        );
        assert!(matches!(
            journal.events.last(),
            Some(Event::ReplyFailed {
                purpose: harness::ReplyPurpose::Summary,
                ..
            })
        ));
        assert_eq!(format!("{:?}", journal.projection), context);
        assert_eq!(model.requests.len(), 1);
        assert!(model.requests[0].1.is_empty());
    }
}

#[test]
fn manual_compaction_checks_focus_identity_and_cancellation_before_publication() {
    let mut empty = Memory::new();
    let mut unused = Script::default();
    assert!(
        manual_runtime(&limits())
            .compact(&mut empty, &mut unused, None, &mut |_| Ok(()))
            .unwrap_err()
            .to_string()
            .contains("Nothing to compact")
    );
    empty
        .append(Event::User {
            text: "A lone request must remain verbatim".into(),
        })
        .unwrap();
    assert!(
        manual_runtime(&limits())
            .compact(&mut empty, &mut unused, None, &mut |_| Ok(()))
            .unwrap_err()
            .to_string()
            .contains("Nothing to compact")
    );
    assert!(unused.requests.is_empty());
    assert_eq!(empty.events.len(), 1);
    let mut journal = Memory::new();
    manual_history(&mut journal, true);
    let before = format!("{:?}", journal.events);
    let mut model = Script::default();
    assert!(
        manual_runtime(&limits())
            .compact(
                &mut journal,
                &mut model,
                Some(&"界".repeat(1366)),
                &mut |_| Ok(())
            )
            .is_err()
    );
    journal.identity = json!("another model");
    assert!(
        manual_runtime(&limits())
            .compact(&mut journal, &mut model, None, &mut |_| Ok(()))
            .is_err()
    );
    assert!(model.requests.is_empty());
    journal.identity = json!("fixture-model");
    struct CancelAfterReply(bool);
    impl Model for CancelAfterReply {
        fn identity(&self) -> Value {
            json!("fixture-model")
        }
        fn check(&self) -> Result<()> {
            if self.0 {
                fail("Cancelled summary")
            } else {
                Ok(())
            }
        }
        fn reply(
            &mut self,
            _: &[Value],
            tools: &[Value],
            _: &mut dyn FnMut(Delta) -> Result<()>,
        ) -> Result<Assistant> {
            assert!(tools.is_empty());
            self.0 = true;
            Ok(answer(vec![], Finish::Stop))
        }
    }
    assert!(
        manual_runtime(&limits())
            .compact(
                &mut journal,
                &mut CancelAfterReply(false),
                None,
                &mut |_| Ok(())
            )
            .unwrap_err()
            .to_string()
            .contains("Cancelled summary")
    );
    assert_eq!(format!("{:?}", journal.events), before);
}

#[test]
fn manual_summary_requests_share_one_finite_budget_without_continuing_the_agent() {
    let mut journal = Memory::new();
    manual_history(&mut journal, true);
    let before = format!("{:?}", journal.events);
    let mut model = Script::default();
    let limits = Limits {
        max_turns: 1,
        context_window: 2048,
        max_output: 128,
    };
    assert!(
        manual_runtime(&limits)
            .compact(&mut journal, &mut model, None, &mut |_| Ok(()))
            .unwrap_err()
            .to_string()
            .contains("request budget")
    );
    assert_eq!(model.requests.len(), 1);
    assert!(model.requests[0].1.is_empty());
    assert_eq!(format!("{:?}", journal.events), before);
}

const SYSTEM: &str = "You are the echo fixture application.";
const SUMMARY: &str = "Summarize the echo fixture history and preserve its unfinished request.";
fn definition() -> Value {
    json!({"type":"function","function":{"name":"echo","parameters":{"type":"object","properties":{"text":{"type":"string"}},"required":["text"],"additionalProperties":false}}})
}
fn answer(calls: Vec<ToolCall>, finish: Finish) -> Assistant {
    Assistant {
        text: "fixture response".into(),
        reasoning: String::new(),
        reasoning_field: None,
        reasoning_details: vec![],
        calls,
        finish,
        usage: Usage::default(),
        response_model: None,
    }
}
fn call(name: &str, arguments: &str) -> ToolCall {
    ToolCall {
        id: "call-1".into(),
        name: name.into(),
        arguments: arguments.into(),
    }
}
fn limits() -> Limits {
    Limits {
        max_turns: 32,
        context_window: 8192,
        max_output: 512,
    }
}

struct Memory {
    identity: Value,
    tools: Vec<Value>,
    events: Vec<Event>,
    projection: Vec<ContextMessage>,
    trace: Rc<RefCell<Vec<String>>>,
    fail_intent: bool,
    fail_user_after: Option<usize>,
}
impl Memory {
    fn new() -> Self {
        Self {
            identity: json!("fixture-model"),
            tools: vec![definition()],
            events: vec![],
            projection: vec![],
            trace: Rc::new(RefCell::new(vec![])),
            fail_intent: false,
            fail_user_after: None,
        }
    }
}
impl Journal for Memory {
    fn identity(&self) -> &Value {
        &self.identity
    }
    fn context(&self) -> Result<Vec<ContextMessage>> {
        Ok(self.projection.clone())
    }
    fn recover_pending(&mut self) -> Result<()> {
        Ok(())
    }
    fn tool_definitions(&self) -> Result<Vec<Value>> {
        Ok(self.tools.clone())
    }
    fn resolve_tool_call(&self, call: &ToolCall) -> Result<ToolCall> {
        let params = call.params()?;
        if call.name != "echo"
            || params.as_object().map(|p| p.len()) != Some(1)
            || !params["text"].is_string()
        {
            return fail("Echo requires exactly one text string");
        }
        Ok(call.clone())
    }
    fn append(&mut self, event: Event) -> Result<()> {
        if matches!(event, Event::User { .. })
            && self.fail_user_after.is_some_and(|n| {
                self.events
                    .iter()
                    .filter(|e| matches!(e, Event::User { .. }))
                    .count()
                    >= n
            })
        {
            return fail("Fixture user commit failure");
        }
        if let Event::ToolStarted { call_id } = &event {
            if self.fail_intent {
                return fail("Fixture intent commit failure");
            }
            self.trace.borrow_mut().push(format!("started:{call_id}"));
        }
        let id = format!("entry-{}", self.events.len());
        let wire = match &event {
            Event::User { text } => Some((json!({"role":"user","content":text}), Some(id.clone()))),
            Event::Assistant { message } => Some((message.wire(), None)),
            Event::ToolResult {
                call_id,
                result,
                is_error,
                ..
            } => Some((
                json!({"role":"tool","tool_call_id":call_id,"content":json!({"result":result,"is_error":is_error}).to_string()}),
                None,
            )),
            Event::Compaction {
                summary,
                first_kept,
                request,
                ..
            } => {
                let at = if first_kept.is_empty() {
                    self.projection.len()
                } else {
                    self.projection
                        .iter()
                        .position(|m| m.entry_id == *first_kept)
                        .ok_or("Unknown retained entry")?
                };
                assert!(harness::compaction_cuts(&self.projection).contains(&at));
                let retained = request.as_ref().map(|r| {
                    self.projection
                        .iter()
                        .find(|m| m.request_id.as_ref() == Some(r))
                        .unwrap()
                        .clone()
                });
                let mut future = vec![ContextMessage {
                    entry_id: id.clone(),
                    wire: harness::summary_wire(summary, retained.is_some()),
                    usage: None,
                    request_id: None,
                }];
                if let Some(retained) = retained {
                    future.push(retained);
                }
                future.extend_from_slice(&self.projection[at..]);
                self.projection = future;
                None
            }
            _ => None,
        };
        if let Some((wire, request_id)) = wire {
            self.projection.push(ContextMessage {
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
#[derive(Default)]
struct Script {
    replies: VecDeque<Assistant>,
    requests: Vec<(Vec<Value>, Vec<Value>)>,
}
impl Model for Script {
    fn identity(&self) -> Value {
        json!("fixture-model")
    }
    fn check(&self) -> Result<()> {
        Ok(())
    }
    fn reply(
        &mut self,
        messages: &[Value],
        tools: &[Value],
        _: &mut dyn FnMut(Delta) -> Result<()>,
    ) -> Result<Assistant> {
        self.requests.push((messages.to_vec(), tools.to_vec()));
        if messages[0]["content"] == SUMMARY {
            let mut summary = answer(vec![], Finish::Stop);
            summary.text = "Earlier echo requests completed; retain the newest request.".into();
            return Ok(summary);
        }
        self.replies
            .pop_front()
            .ok_or_else(|| std::io::Error::other("Unexpected model request").into())
    }
}
struct Echo {
    trace: Rc<RefCell<Vec<String>>>,
}
impl Executor for Echo {
    fn execute(
        &mut self,
        call: &ToolCall,
        progress: &mut dyn FnMut(Value) -> Result<()>,
    ) -> Result<Value> {
        assert_eq!(
            self.trace.borrow().last(),
            Some(&format!("started:{}", call.id))
        );
        self.trace.borrow_mut().push(format!("execute:{}", call.id));
        progress(json!({"echo":"running"}))?;
        Ok(json!({"echo":call.params()?["text"]}))
    }
}

#[test]
fn custom_application_uses_its_prompts_registry_and_journal_before_execution() {
    let mut journal = Memory::new();
    let mut executor = Echo {
        trace: journal.trace.clone(),
    };
    let mut model = Script {
        replies: [
            answer(vec![call("echo", r#"{"text":"hello"}"#)], Finish::ToolCalls),
            answer(vec![], Finish::Stop),
        ]
        .into(),
        ..Default::default()
    };
    let limits = limits();
    let runtime = Runtime {
        prompts: Prompts {
            system: SYSTEM,
            summary: SUMMARY,
        },
        limits: &limits,
    };
    runtime
        .run(
            &mut journal,
            Some("Echo hello"),
            &mut model,
            &mut executor,
            &mut |_| Ok(()),
        )
        .unwrap();
    assert_eq!(
        *journal.trace.borrow(),
        vec!["started:call-1", "execute:call-1"]
    );
    assert_eq!(model.requests.len(), 2);
    for (messages, tools) in &model.requests {
        assert_eq!(messages[0]["content"], SYSTEM);
        assert_eq!(tools, &vec![definition()]);
    }
    assert!(journal.events.iter().any(|e|matches!(e,Event::ToolResult {result,is_error:false,..} if result==&json!({"echo":"hello"}))));
}

#[test]
fn unregistered_truncated_and_invalid_application_calls_never_reach_execution() {
    for (call, finish) in [
        (
            call("photos_delete", r#"{"text":"hello"}"#),
            Finish::ToolCalls,
        ),
        (call("echo", r#"{"text":"hello"}"#), Finish::Length),
        (
            call("echo", r#"{"text":"first","text":"second"}"#),
            Finish::ToolCalls,
        ),
        (call("echo", r#"{"text":false}"#), Finish::ToolCalls),
    ] {
        let mut journal = Memory::new();
        let mut executor = Echo {
            trace: journal.trace.clone(),
        };
        let mut model = Script {
            replies: [answer(vec![call], finish), answer(vec![], Finish::Stop)].into(),
            ..Default::default()
        };
        Runtime {
            prompts: Prompts {
                system: SYSTEM,
                summary: SUMMARY,
            },
            limits: &limits(),
        }
        .run(
            &mut journal,
            Some("fixture"),
            &mut model,
            &mut executor,
            &mut |_| Ok(()),
        )
        .unwrap();
        assert!(journal.trace.borrow().is_empty());
        assert!(
            journal
                .events
                .iter()
                .any(|e| matches!(e, Event::ToolResult { is_error: true, .. }))
        );
    }
}

#[test]
fn custom_summary_prompt_is_used_without_losing_the_current_request() {
    let mut journal = Memory::new();
    for i in 0..8 {
        journal
            .append(Event::User {
                text: format!("old request {i}"),
            })
            .unwrap();
        let mut message = answer(vec![], Finish::Stop);
        message.text = "old response ".repeat(450);
        journal.append(Event::Assistant { message }).unwrap();
    }
    let mut executor = Echo {
        trace: journal.trace.clone(),
    };
    let mut model = Script {
        replies: [answer(vec![], Finish::Stop)].into(),
        ..Default::default()
    };
    let limits = Limits {
        context_window: 4096,
        ..limits()
    };
    Runtime {
        prompts: Prompts {
            system: SYSTEM,
            summary: SUMMARY,
        },
        limits: &limits,
    }
    .run(
        &mut journal,
        Some("KEEP THIS EXACT CURRENT REQUEST"),
        &mut model,
        &mut executor,
        &mut |_| Ok(()),
    )
    .unwrap();
    assert!(
        model
            .requests
            .iter()
            .any(|(m, t)| m[0]["content"] == SUMMARY && t.is_empty())
    );
    let (last, tools) = model.requests.last().unwrap();
    assert_eq!(last[0]["content"], SYSTEM);
    assert_eq!(tools, &vec![definition()]);
    assert!(
        last.iter()
            .any(|m| m["content"] == "KEEP THIS EXACT CURRENT REQUEST")
    );
    assert!(
        journal
            .events
            .iter()
            .any(|e| matches!(e, Event::Compaction { .. }))
    );
}

#[test]
fn application_system_prompt_is_included_in_context_limits_before_model_access() {
    let mut journal = Memory::new();
    let mut executor = Echo {
        trace: journal.trace.clone(),
    };
    let mut model = Script::default();
    let system = "s".repeat(65536);
    let limits = Limits {
        context_window: 1024,
        max_output: 256,
        ..limits()
    };
    let result = Runtime {
        prompts: Prompts {
            system: &system,
            summary: SUMMARY,
        },
        limits: &limits,
    }
    .run(
        &mut journal,
        Some("keep this request"),
        &mut model,
        &mut executor,
        &mut |_| Ok(()),
    );
    assert!(result.is_err());
    assert!(model.requests.is_empty());
    assert!(journal.trace.borrow().is_empty());
    assert!(matches!(journal.events.first(),Some(Event::User {text}) if text=="keep this request"));
}

#[test]
fn failed_journal_intent_and_duplicate_tool_registration_stop_before_execution() {
    for failed_intent in [true, false] {
        let mut journal = Memory::new();
        journal.fail_intent = failed_intent;
        if !failed_intent {
            journal.tools.push(definition());
        }
        let mut executor = Echo {
            trace: journal.trace.clone(),
        };
        let mut model = Script {
            replies: [answer(
                vec![call("echo", r#"{"text":"hello"}"#)],
                Finish::ToolCalls,
            )]
            .into(),
            ..Default::default()
        };
        let result = Runtime {
            prompts: Prompts {
                system: SYSTEM,
                summary: SUMMARY,
            },
            limits: &limits(),
        }
        .run(
            &mut journal,
            Some("fixture"),
            &mut model,
            &mut executor,
            &mut |_| Ok(()),
        );
        assert!(result.is_err());
        assert!(journal.trace.borrow().is_empty());
        if !failed_intent {
            assert!(model.requests.is_empty());
        }
    }
}
