use super::*;
use harness::RunControl;
struct Control {
    steering: VecDeque<String>,
    follow: VecDeque<String>,
    all: bool,
    automatic: bool,
    selected_follow: bool,
    acknowledgements: usize,
}
impl Default for Control {
    fn default() -> Self {
        Self {
            steering: VecDeque::new(),
            follow: VecDeque::new(),
            all: false,
            automatic: true,
            selected_follow: false,
            acknowledgements: 0,
        }
    }
}
impl RunControl for Control {
    fn next_messages(&mut self, finished: bool) -> Result<Vec<String>> {
        self.selected_follow = self.steering.is_empty() && finished;
        let q = if self.selected_follow {
            &self.follow
        } else {
            &self.steering
        };
        Ok(q.iter()
            .take(if self.all { 32 } else { 1 })
            .cloned()
            .collect())
    }
    fn accepted(&mut self) -> Result<()> {
        if self.selected_follow {
            self.follow.pop_front();
        } else {
            self.steering.pop_front();
        }
        self.acknowledgements += 1;
        Ok(())
    }
    fn automatic_compaction(&mut self) -> Result<bool> {
        Ok(self.automatic)
    }
}
fn runtime(limits: &Limits) -> Runtime<'_> {
    Runtime {
        prompts: Prompts {
            system: SYSTEM,
            summary: SUMMARY,
        },
        limits,
    }
}
fn executor(j: &Memory) -> Echo {
    Echo {
        trace: j.trace.clone(),
    }
}
#[test]
fn empty_journal_admits_controlled_input_before_the_first_model_request() {
    for all in [false, true] {
        let mut journal = Memory::new();
        let mut tools = executor(&journal);
        let mut model = Script {
            replies: [answer(vec![], Finish::Stop), answer(vec![], Finish::Stop)].into(),
            ..Default::default()
        };
        let mut input = Control {
            steering: ["first queued".into(), "second queued".into()].into(),
            all,
            ..Default::default()
        };
        runtime(&limits())
            .run_with_control(
                &mut journal,
                None,
                &mut model,
                &mut tools,
                &mut |_| Ok(()),
                &mut input,
            )
            .unwrap();
        let users: Vec<_> = journal
            .events
            .iter()
            .filter_map(|event| match event {
                Event::User { text } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(users, ["first queued", "second queued"]);
        assert_eq!(input.acknowledgements, 2);
        assert!(input.steering.is_empty());
        assert_eq!(model.requests.len(), if all { 1 } else { 2 });
        assert_eq!(model.requests[0].0[1]["content"], "first queued");
    }
}

#[test]
fn empty_journal_validates_or_refuses_initial_batch_without_acknowledging_it() {
    for invalid in [true, false] {
        let mut journal = Memory::new();
        if !invalid {
            journal.fail_user_after = Some(0);
        }
        let mut tools = executor(&journal);
        let mut model = Script::default();
        let mut input = Control {
            steering: [
                "first queued".into(),
                if invalid {
                    " ".into()
                } else {
                    "second queued".into()
                },
            ]
            .into(),
            all: true,
            ..Default::default()
        };
        let error = runtime(&limits())
            .run_with_control(
                &mut journal,
                None,
                &mut model,
                &mut tools,
                &mut |_| Ok(()),
                &mut input,
            )
            .unwrap_err();
        assert!(error.to_string().contains(if invalid {
            "input bounds"
        } else {
            "Fixture user commit failure"
        }));
        assert!(journal.events.is_empty() && model.requests.is_empty());
        assert_eq!(input.steering.len(), 2);
        assert_eq!(input.acknowledgements, 0);
    }
}

#[test]
fn batch_control_keeps_separate_messages_and_one_mode_delivers_once_per_response() {
    for all in [false, true] {
        let mut journal = Memory::new();
        let mut tools = executor(&journal);
        let mut model = Script {
            replies: (0..5).map(|_| answer(vec![], Finish::Stop)).collect(),
            ..Default::default()
        };
        let mut input = Control {
            steering: ["s1", "s2", "s3"].map(String::from).into(),
            follow: ["f1", "f2"].map(String::from).into(),
            all,
            ..Default::default()
        };
        runtime(&limits())
            .run_with_control(
                &mut journal,
                Some("original"),
                &mut model,
                &mut tools,
                &mut |_| Ok(()),
                &mut input,
            )
            .unwrap();
        let counts: Vec<_> = model
            .requests
            .iter()
            .map(|(messages, _)| messages.iter().filter(|m| m["role"] == "user").count())
            .collect();
        assert_eq!(counts, if all { vec![4, 6] } else { vec![2, 3, 4, 5, 6] });
        let users: Vec<_> = journal
            .events
            .iter()
            .filter_map(|e| {
                if let Event::User { text } = e {
                    Some(text.as_str())
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(users, vec!["original", "s1", "s2", "s3", "f1", "f2"]);
        assert_eq!(input.acknowledgements, 5);
    }
}
#[test]
fn batch_followups_wait_for_complete_tool_batches_and_resume_completed_history() {
    let mut journal = Memory::new();
    let mut tools = executor(&journal);
    journal.append(Event::User { text: "old".into() }).unwrap();
    journal
        .append(Event::Assistant {
            message: answer(vec![], Finish::Stop),
        })
        .unwrap();
    let mut model = Script {
        replies: [
            answer(vec![call("echo", r#"{"text":"ok"}"#)], Finish::ToolCalls),
            answer(vec![], Finish::Stop),
            answer(vec![], Finish::Stop),
        ]
        .into(),
        ..Default::default()
    };
    let mut input = Control {
        steering: ["new".into()].into(),
        follow: ["later1".into(), "later2".into()].into(),
        all: true,
        ..Default::default()
    };
    runtime(&limits())
        .run_with_control(
            &mut journal,
            None,
            &mut model,
            &mut tools,
            &mut |_| Ok(()),
            &mut input,
        )
        .unwrap();
    let users = |index: usize| {
        model.requests[index]
            .0
            .iter()
            .filter(|m| m["role"] == "user")
            .map(|m| m["content"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(users(0), vec![json!("old"), json!("new")]);
    assert_eq!(users(1), users(0));
    assert_eq!(
        users(2),
        vec![json!("old"), json!("new"), json!("later1"), json!("later2")]
    );
    assert_eq!(
        journal
            .trace
            .borrow()
            .iter()
            .filter(|e| e.starts_with("execute:"))
            .count(),
        1
    );
}
#[test]
fn batch_admission_validates_every_message_before_writing_and_retains_unaccepted_input() {
    for invalid in [true, false] {
        let mut journal = Memory::new();
        let mut tools = executor(&journal);
        let mut model = Script::default();
        if !invalid {
            journal.fail_user_after = Some(2);
        }
        let mut input = Control {
            steering: [
                "first".into(),
                if invalid { " ".into() } else { "second".into() },
            ]
            .into(),
            all: true,
            ..Default::default()
        };
        assert!(
            runtime(&limits())
                .run_with_control(
                    &mut journal,
                    Some("original"),
                    &mut model,
                    &mut tools,
                    &mut |_| Ok(()),
                    &mut input
                )
                .is_err()
        );
        assert!(model.requests.is_empty());
        assert_eq!(input.acknowledgements, if invalid { 0 } else { 1 });
        assert_eq!(input.steering.len(), if invalid { 2 } else { 1 });
        assert_eq!(
            journal
                .events
                .iter()
                .filter(|e| matches!(e, Event::User { .. }))
                .count(),
            if invalid { 1 } else { 2 }
        );
    }
}
#[test]
fn failed_acknowledgment_keeps_committed_input_and_requires_host_reconciliation() {
    struct FailingAck {
        input: Control,
        remove_before_failure: bool,
        fail: bool,
    }
    impl RunControl for FailingAck {
        fn next_messages(&mut self, finished: bool) -> Result<Vec<String>> {
            self.input.next_messages(finished)
        }
        fn accepted(&mut self) -> Result<()> {
            if self.fail {
                if self.remove_before_failure {
                    self.input.accepted()?;
                }
                return fail("fixture acknowledgment failed");
            }
            self.input.accepted()
        }
    }
    for remove_before_failure in [false, true] {
        let mut journal = Memory::new();
        let mut tools = executor(&journal);
        let mut model = Script::default();
        let mut input = FailingAck {
            input: Control {
                steering: ["first queued".into(), "second queued".into()].into(),
                all: true,
                ..Default::default()
            },
            remove_before_failure,
            fail: true,
        };
        let error = runtime(&limits())
            .run_with_control(
                &mut journal,
                Some("original"),
                &mut model,
                &mut tools,
                &mut |_| Ok(()),
                &mut input,
            )
            .unwrap_err();
        assert!(error.to_string().contains("fixture acknowledgment failed"));
        assert!(model.requests.is_empty());
        assert_eq!(
            input.input.steering.len(),
            if remove_before_failure { 1 } else { 2 }
        );
        let users = |journal: &Memory| {
            journal
                .events
                .iter()
                .filter_map(|e| match e {
                    Event::User { text } => Some(text.clone()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(users(&journal), ["original", "first queued"]);
        assert!(matches!(
            journal.events.last(),
            Some(Event::Interrupted { .. })
        ));

        // This host knows which queue entry matches the committed event. The
        // generic callback has no durable queue ID or atomic cross-store commit.
        if !remove_before_failure {
            assert_eq!(
                input.input.steering.pop_front().as_deref(),
                Some("first queued")
            );
        }
        input.fail = false;
        model.replies.push_back(answer(vec![], Finish::Stop));
        runtime(&limits())
            .run_with_control(
                &mut journal,
                None,
                &mut model,
                &mut tools,
                &mut |_| Ok(()),
                &mut input,
            )
            .unwrap();
        assert_eq!(
            users(&journal),
            ["original", "first queued", "second queued"]
        );
        assert!(input.input.steering.is_empty());
        assert_eq!(model.requests.len(), 1);
    }
}
#[test]
fn disabled_auto_compaction_refuses_context_pressure_without_summary_or_model_request() {
    let mut journal = Memory::new();
    manual_history(&mut journal, false);
    let before = journal.events.len();
    let mut tools = executor(&journal);
    let mut model = Script::default();
    let mut input = Control {
        automatic: false,
        ..Default::default()
    };
    let limit = Limits {
        context_window: 1024,
        max_output: 128,
        ..limits()
    };
    let error = runtime(&limit)
        .run_with_control(
            &mut journal,
            None,
            &mut model,
            &mut tools,
            &mut |_| Ok(()),
            &mut input,
        )
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("Automatic compaction is disabled")
    );
    assert!(model.requests.is_empty());
    assert!(
        !journal.events[before..]
            .iter()
            .any(|e| matches!(e, Event::Compaction { .. }))
    );
}
#[test]
fn disabled_auto_compaction_does_not_retry_provider_overflow_or_execute_pressure_truncated_tools() {
    struct Overflow(usize);
    impl Model for Overflow {
        fn identity(&self) -> Value {
            json!("fixture-model")
        }
        fn check(&self) -> Result<()> {
            Ok(())
        }
        fn reply(
            &mut self,
            _: &[Value],
            _: &[Value],
            _: &mut dyn FnMut(Delta) -> Result<()>,
        ) -> Result<Assistant> {
            self.0 += 1;
            Err(crate::ContextOverflow.into())
        }
    }
    let mut journal = Memory::new();
    let mut tools = executor(&journal);
    let mut model = Overflow(0);
    let mut input = Control {
        automatic: false,
        ..Default::default()
    };
    let err = runtime(&limits())
        .run_with_control(
            &mut journal,
            Some("small request"),
            &mut model,
            &mut tools,
            &mut |_| Ok(()),
            &mut input,
        )
        .unwrap_err();
    assert!(err.is::<crate::ContextOverflow>());
    assert_eq!(model.0, 1);
    let mut journal = Memory::new();
    let mut tools = executor(&journal);
    let mut message = answer(
        vec![call("echo", r#"{"text":"not executed"}"#)],
        Finish::Length,
    );
    message.usage.input = 8000;
    message.usage.output = 1;
    let mut model = Script {
        replies: [message].into(),
        ..Default::default()
    };
    assert!(
        runtime(&limits())
            .run_with_control(
                &mut journal,
                Some("small request"),
                &mut model,
                &mut tools,
                &mut |_| Ok(()),
                &mut input
            )
            .is_err()
    );
    assert_eq!(model.requests.len(), 1);
    assert!(journal.trace.borrow().is_empty());
    assert!(
        journal
            .events
            .iter()
            .any(|e| matches!(e, Event::ToolResult { is_error: true, .. }))
    );
    assert!(
        !journal
            .events
            .iter()
            .any(|e| matches!(e, Event::Compaction { .. }))
    );
}
#[test]
fn compaction_keeps_current_human_batch_verbatim_and_refuses_to_summarize_it_alone() {
    let mut journal = Memory::new();
    manual_history(&mut journal, false);
    journal
        .append(Event::User {
            text: "Second objective 界".into(),
        })
        .unwrap();
    journal
        .append(Event::User {
            text: "Third objective ☃".into(),
        })
        .unwrap();
    let mut model = Script {
        replies: [answer(vec![], Finish::Stop)].into(),
        ..Default::default()
    };
    let limit = limits();
    runtime(&limit)
        .compact(&mut journal, &mut model, None, &mut |_| Ok(()))
        .unwrap();
    let messages = journal.context().unwrap();
    assert!(
        messages
            .iter()
            .any(|m| m.wire["content"] == "Second objective 界")
    );
    assert!(
        messages
            .iter()
            .any(|m| m.wire["content"] == "Third objective ☃")
    );
    let mut journal = Memory::new();
    journal
        .append(Event::User {
            text: "one".repeat(600),
        })
        .unwrap();
    journal
        .append(Event::User {
            text: "two".repeat(600),
        })
        .unwrap();
    let mut model = Script::default();
    assert!(
        runtime(&Limits {
            context_window: 1024,
            max_output: 128,
            ..limits()
        })
        .compact(&mut journal, &mut model, None, &mut |_| Ok(()))
        .is_err()
    );
    assert!(model.requests.is_empty());
}
