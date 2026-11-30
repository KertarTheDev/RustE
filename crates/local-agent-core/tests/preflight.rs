//! Public preflight must be usable before constructing persistent adapters.
use local_agent_core::{
    Result,
    chat::{Assistant, Delta, ToolCall},
    harness::{
        AgentEvent, ContextMessage, Event, Executor, Journal, Limits, Model, Prompts, RunControl,
        Runtime,
    },
};
use serde_json::Value;

fn limits() -> Limits {
    Limits {
        max_turns: 128,
        context_window: 8192,
        max_output: 512,
    }
}
fn runtime(limits: &Limits) -> Runtime<'_> {
    Runtime {
        prompts: Prompts {
            system: "Application policy",
            summary: "Summarize history",
        },
        limits,
    }
}

#[test]
fn public_preflight_validates_prompt_and_limit_edges_without_adapters() {
    let mut bounds = limits();
    assert!(runtime(&bounds).validate().is_ok());
    for max_turns in [0, 10001] {
        bounds = limits();
        bounds.max_turns = max_turns;
        assert!(runtime(&bounds).validate().is_err());
    }
    bounds = limits();
    bounds.context_window = 1023;
    assert!(runtime(&bounds).validate().is_err());
    for max_output in [0, 8192, 8193, usize::MAX] {
        bounds = limits();
        bounds.max_output = max_output;
        assert!(runtime(&bounds).validate().is_err());
    }
    bounds = limits();
    bounds.max_turns = 10000;
    bounds.context_window = 1024;
    bounds.max_output = 1023;
    assert!(runtime(&bounds).validate().is_ok());
    let long = "x".repeat(1024 * 1024 + 1);
    for bad in ["", " \n\t", &long] {
        for prompts in [
            Prompts {
                system: bad,
                summary: "Summary",
            },
            Prompts {
                system: "Policy",
                summary: bad,
            },
        ] {
            assert!(
                Runtime {
                    prompts,
                    limits: &limits()
                }
                .validate()
                .is_err()
            );
        }
    }
    let largest = "x".repeat(1024 * 1024);
    assert!(
        Runtime {
            prompts: Prompts {
                system: &largest,
                summary: &largest
            },
            limits: &limits()
        }
        .validate()
        .is_ok()
    );
}

struct Never;
impl Model for Never {
    fn identity(&self) -> Value {
        panic!("model identity called before preflight")
    }
    fn check(&self) -> Result<()> {
        panic!("model check called before preflight")
    }
    fn reply(
        &mut self,
        _: &[Value],
        _: &[Value],
        _: &mut dyn FnMut(Delta) -> Result<()>,
    ) -> Result<Assistant> {
        panic!("model reply called before preflight")
    }
}
impl Executor for Never {
    fn execute(&mut self, _: &ToolCall, _: &mut dyn FnMut(Value) -> Result<()>) -> Result<Value> {
        panic!("executor called before preflight")
    }
}
impl Journal for Never {
    fn identity(&self) -> &Value {
        panic!("journal identity called before preflight")
    }
    fn context(&self) -> Result<Vec<ContextMessage>> {
        panic!("journal context called before preflight")
    }
    fn recover_pending(&mut self) -> Result<()> {
        panic!("journal recovery called before preflight")
    }
    fn append(&mut self, _: Event) -> Result<()> {
        panic!("journal append called before preflight")
    }
    fn tool_definitions(&self) -> Result<Vec<Value>> {
        panic!("journal tools called before preflight")
    }
    fn resolve_tool_call(&self, _: &ToolCall) -> Result<ToolCall> {
        panic!("journal resolution called before preflight")
    }
}
impl RunControl for Never {
    fn retry_policy(&mut self) -> Result<local_agent_core::harness::RetryPolicy> {
        panic!("controller called before preflight")
    }
    fn next_messages(&mut self, _: bool) -> Result<Vec<String>> {
        panic!("input called before preflight")
    }
}

#[test]
fn every_runtime_entry_point_checks_limits_before_application_callbacks() {
    let mut bounds = limits();
    bounds.max_output = bounds.context_window;
    let api = runtime(&bounds);
    let emit = &mut |_: AgentEvent| -> Result<()> { panic!("event emitted before preflight") };
    let next = &mut |_| -> Result<Option<String>> { panic!("input read before preflight") };
    for result in [
        api.run(&mut Never, Some("Request"), &mut Never, &mut Never, emit)
            .map(|_| ()),
        api.run_controlled(
            &mut Never,
            Some("Request"),
            &mut Never,
            &mut Never,
            emit,
            next,
        )
        .map(|_| ()),
        api.run_with_control(
            &mut Never,
            Some("Request"),
            &mut Never,
            &mut Never,
            emit,
            &mut Never,
        )
        .map(|_| ()),
        api.compact(&mut Never, &mut Never, None, emit).map(|_| ()),
        api.compact_with_control(&mut Never, &mut Never, None, emit, &mut Never)
            .map(|_| ()),
    ] {
        assert_eq!(result.unwrap_err().to_string(), "Invalid agent limits");
    }
}
