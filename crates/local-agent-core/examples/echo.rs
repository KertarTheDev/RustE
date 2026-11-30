//! Offline trait-wiring example. The model is scripted and the journal volatile.
//! No provider, network, filesystem tool, durable continuation or accuracy claim.
use local_agent_core::{
    Result,
    chat::{Assistant, Delta, Finish, ToolCall, Usage},
    fail,
    harness::{ContextMessage, Event, Executor, Journal, Limits, Model, Prompts, Runtime},
};
use serde_json::{Value, json};

fn identity() -> Value {
    json!({"provider":"offline-example","model":"scripted-echo"})
}
fn definition() -> Value {
    json!({"type":"function","function":{"name":"echo","parameters":{"type":"object","properties":{"text":{"type":"string"}},"required":["text"],"additionalProperties":false}}})
}
fn text(call: &ToolCall) -> Result<String> {
    let params = call.params()?;
    if call.name != "echo" || params.as_object().map(|p| p.len()) != Some(1) {
        return fail("The example only accepts echo with one text string");
    }
    Ok(params["text"]
        .as_str()
        .ok_or("Echo text must be a string")?
        .into())
}

struct VolatileJournal {
    identity: Value,
    messages: Vec<ContextMessage>,
    events: Vec<Event>,
    pending: Option<String>,
    sequence: usize,
}
impl Journal for VolatileJournal {
    fn identity(&self) -> &Value {
        &self.identity
    }
    fn context(&self) -> Result<Vec<ContextMessage>> {
        Ok(self.messages.clone())
    }
    fn recover_pending(&mut self) -> Result<()> {
        if self.pending.is_some() {
            return fail("This volatile example cannot resume an interrupted action");
        }
        Ok(())
    }
    fn tool_definitions(&self) -> Result<Vec<Value>> {
        Ok(vec![definition()])
    }
    fn resolve_tool_call(&self, call: &ToolCall) -> Result<ToolCall> {
        text(call)?;
        Ok(call.clone())
    }
    fn append(&mut self, event: Event) -> Result<()> {
        let id = format!("event-{}", self.sequence);
        self.sequence += 1;
        let saved = event.clone();
        let (wire, request_id) = match event {
            Event::User { text } => (json!({"role":"user","content":text}), Some(id.clone())),
            Event::Assistant { message } => (message.wire(), None),
            Event::ToolStarted { call_id } => {
                if self.pending.is_some() {
                    return fail("Example action is already pending");
                }
                self.pending = Some(call_id);
                self.events.push(saved);
                return Ok(());
            }
            Event::ToolResult {
                call_id,
                result,
                is_error,
                ..
            } => {
                if self
                    .pending
                    .as_ref()
                    .is_some_and(|pending| pending != &call_id)
                {
                    return fail("Mismatched example tool result");
                }
                if self.pending.is_none() && !is_error {
                    return fail("Successful example tool result has no recorded intent");
                }
                self.pending = None;
                (
                    json!({"role":"tool","tool_call_id":call_id,"content":json!({"is_error":is_error,"result":result}).to_string()}),
                    None,
                )
            }
            Event::Interrupted { .. } | Event::ReplyFailed { .. } => {
                self.events.push(saved);
                return Ok(());
            }
            Event::Compaction { .. } => {
                return fail("The bounded echo example does not implement compaction storage");
            }
        };
        self.messages.push(ContextMessage {
            entry_id: id,
            wire,
            usage: None,
            request_id,
        });
        self.events.push(saved);
        Ok(())
    }
}
struct Echo;
impl Executor for Echo {
    fn execute(
        &mut self,
        call: &ToolCall,
        _: &mut dyn FnMut(Value) -> Result<()>,
    ) -> Result<Value> {
        Ok(json!({"echo":text(call)?}))
    }
}
struct ScriptedModel;
impl Model for ScriptedModel {
    fn identity(&self) -> Value {
        identity()
    }
    fn check(&self) -> Result<()> {
        Ok(())
    }
    fn reply(
        &mut self,
        messages: &[Value],
        _: &[Value],
        _: &mut dyn FnMut(Delta) -> Result<()>,
    ) -> Result<Assistant> {
        let last = messages.last().ok_or("Missing example request")?;
        let (text, calls, finish) = if last["role"] == "tool" {
            let result: Value =
                serde_json::from_str(last["content"].as_str().ok_or("Missing tool result")?)?;
            if result["is_error"] != false {
                return fail("Echo failed");
            }
            (
                result["result"]["echo"]
                    .as_str()
                    .ok_or("Invalid echo result")?
                    .into(),
                vec![],
                Finish::Stop,
            )
        } else {
            let text = last["content"].as_str().ok_or("Missing example text")?;
            (
                String::new(),
                vec![ToolCall {
                    id: "echo-1".into(),
                    name: "echo".into(),
                    arguments: json!({"text":text}).to_string(),
                }],
                Finish::ToolCalls,
            )
        };
        Ok(Assistant {
            text,
            calls,
            finish,
            usage: Usage::default(),
            reasoning: String::new(),
            reasoning_field: None,
            reasoning_details: vec![],
            response_model: Some("scripted-echo".into()),
        })
    }
}
fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let message = args.next().unwrap_or_else(|| "hello".into());
    let message = message.to_str().ok_or("Echo message must be UTF-8")?;
    if args.next().is_some() || message.is_empty() || message.len() > 1024 {
        return fail("Use echo [MESSAGE], with 1..1024 UTF-8 bytes");
    }
    let mut journal = VolatileJournal {
        identity: identity(),
        messages: vec![],
        events: vec![],
        pending: None,
        sequence: 0,
    };
    let limits = Limits {
        max_turns: 4,
        context_window: 8192,
        max_output: 256,
    };
    let reply = Runtime {
        prompts: Prompts {
            system: "Use the registered echo tool for this offline example.",
            summary: "Summarize the offline example.",
        },
        limits: &limits,
    }
    .run(
        &mut journal,
        Some(message),
        &mut ScriptedModel,
        &mut Echo,
        &mut |_| Ok(()),
    )?;
    println!(
        "{}",
        json!({"echo":reply.text,"provider":"scripted-offline-example","durable":false})
    );
    Ok(())
}
