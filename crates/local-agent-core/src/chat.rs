//! Streaming OpenAI-compatible provider port from the pinned Pi reference.
//! Attribution: NOTICE.md and LICENSES/Pi-MIT.txt. No partial call gains authority.
use crate::{
    Result, fail,
    overflow::{ContextOverflow, context_overflow},
    strict_json,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{BufRead, BufReader, Read},
};
mod failure;
pub use failure::{
    PartialReply, PartialToolCall, ReplyFailure, ReplyFailureKind, StreamFailure, StreamFailureKind,
};

pub const MAX_STREAM: u64 = 64 * 1024 * 1024;
const MAX_EVENT: usize = 1024 * 1024;
const MAX_CONTENT: usize = 4 * 1024 * 1024;
pub const MAX_ARGUMENTS: usize = 65536;
pub const MAX_TOOLS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Finish {
    Stop,
    ToolCalls,
    Length,
}
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Usage {
    pub input: u64,
    pub output: u64,
    pub cached: u64,
    /// Whether this response supplied both input and output counters. None
    /// denotes a legacy record whose reporting coverage was not recorded.
    /// False also covers partial reports; their available counters are retained.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reported: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<UsageDetails>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<Box<crate::pricing::Snapshot>>,
}
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UsageDetails {
    pub input_reported: bool,
    pub output_reported: bool,
    pub cache_read_reported: bool,
    pub cache_write_reported: bool,
    pub cache_write: u64,
}
impl Usage {
    pub fn validate_counters(&self) -> Result<()> {
        if let Some(details) = &self.details
            && (self.reported != Some(details.input_reported && details.output_reported)
                || (!details.input_reported && self.input != 0)
                || (!details.output_reported && self.output != 0)
                || (!details.cache_read_reported && self.cached != 0)
                || (!details.cache_write_reported && details.cache_write != 0)
                || (details.input_reported
                    && self
                        .cached
                        .checked_add(details.cache_write)
                        .is_none_or(|v| v > self.input)))
        {
            return fail("Inconsistent reported token categories");
        }
        Ok(())
    }
    pub fn validate(&self) -> Result<()> {
        self.validate_counters()?;
        if let Some(cost) = &self.cost {
            cost.validate_for(self)?;
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}
impl ToolCall {
    pub fn params(&self) -> Result<Value> {
        if self.arguments.len() > MAX_ARGUMENTS {
            return fail("Tool arguments too large");
        }
        let value = strict_json::parse(self.arguments.as_bytes())?;
        if !value.is_object() {
            return fail("Tool arguments must be a JSON object");
        }
        Ok(value)
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assistant {
    pub text: String,
    pub reasoning: String,
    pub reasoning_field: Option<String>,
    pub reasoning_details: Vec<Value>,
    pub calls: Vec<ToolCall>,
    pub finish: Finish,
    pub usage: Usage,
    pub response_model: Option<String>,
}
impl Assistant {
    pub fn wire(&self) -> Value {
        let mut value = json!({"role":"assistant","content":self.text});
        if !self.calls.is_empty() {
            value["tool_calls"] = json!(
                self.calls
                    .iter()
                    .map(|call| json!({"id":call.id,"type":"function",
                "function":{"name":call.name,"arguments":call.arguments}}))
                    .collect::<Vec<_>>()
            );
        }
        if let Some(field) = &self.reasoning_field {
            value[field] = json!(self.reasoning);
        }
        if !self.reasoning_details.is_empty() {
            value["reasoning_details"] = json!(self.reasoning_details);
        }
        value
    }
    pub fn validate(&self) -> Result<()> {
        self.usage.validate()?;
        if self.text.len() > MAX_CONTENT
            || self.reasoning.len() > MAX_CONTENT
            || self.calls.len() > MAX_TOOLS
            || self
                .reasoning_field
                .as_ref()
                .is_some_and(|s| !REASONING_FIELDS.contains(&s.as_str()))
            || self
                .response_model
                .as_ref()
                .is_some_and(|s| s.len() > 512 || s.chars().any(char::is_control))
            || serde_json::to_vec(&self.reasoning_details)?.len() > MAX_CONTENT
        {
            return fail("Invalid assistant message limits");
        }
        let mut ids = BTreeSet::new();
        for call in &self.calls {
            if !call_id(&call.id)
                || !identifier(&call.name)
                || call.arguments.len() > MAX_ARGUMENTS
                || !ids.insert(&call.id)
            {
                return fail("Invalid or duplicate assistant tool identity");
            }
        }
        if self.finish == Finish::ToolCalls && self.calls.is_empty() {
            return fail("Missing completed tool call");
        }
        Ok(())
    }
}
fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
}
fn call_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 256 && s.bytes().all(|b| b.is_ascii_graphic())
}
#[derive(Debug, Clone, PartialEq)]
pub enum Delta {
    Text(String),
    Reasoning(String),
    Tool { index: usize, arguments: String },
}
const REASONING_FIELDS: [&str; 3] = ["reasoning_content", "reasoning", "reasoning_text"];

#[derive(Default)]
struct PartialCall {
    id: String,
    name: String,
    arguments: String,
}
#[derive(Default)]
struct State {
    text: String,
    reasoning: String,
    reasoning_field: Option<String>,
    details: Vec<Value>,
    details_bytes: usize,
    calls: BTreeMap<usize, PartialCall>,
    finish: Option<Finish>,
    usage: Usage,
    model: Option<String>,
}
fn append(target: &mut String, text: &str, limit: usize) -> Result<()> {
    if target.len().saturating_add(text.len()) > limit {
        return fail("Assistant stream exceeds configured bounds");
    }
    target.push_str(text);
    Ok(())
}
fn optional_text<'a>(value: &'a Value, key: &str) -> Result<Option<&'a str>> {
    match value.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        _ => fail("Malformed assistant stream field"),
    }
}
fn number(value: &Value, key: &str) -> Result<u64> {
    match value.get(key) {
        None | Some(Value::Null) => Ok(0),
        Some(v) => v
            .as_u64()
            .ok_or_else(|| std::io::Error::other("Malformed token usage").into()),
    }
}
impl State {
    fn chunk(&mut self, value: Value, emit: &mut dyn FnMut(Delta) -> Result<()>) -> Result<()> {
        if value.get("error").is_some_and(context_overflow) {
            return Err(ContextOverflow.into());
        }
        if value.get("error").is_some() {
            return Err(failure::ProviderFailure(
                crate::retry::classify_provider_error(&value, false) == ReplyFailureKind::Transient,
            )
            .into());
        }
        if !value.is_object() {
            return fail("Provider returned an invalid stream or error");
        }
        if let Some(model) = optional_text(&value, "model")? {
            if self.model.as_ref().is_some_and(|old| old != model) {
                return fail("Provider changed model within one response");
            }
            if model.len() > 512 || model.chars().any(char::is_control) {
                return fail("Invalid response model identity");
            }
            self.model = Some(model.into());
        }
        if let Some(usage) = value.get("usage").filter(|v| !v.is_null()) {
            self.usage(usage)?;
        }
        let choices = value
            .get("choices")
            .and_then(Value::as_array)
            .ok_or("Missing stream choices")?;
        if choices.is_empty() {
            return Ok(());
        }
        if choices.len() != 1 || number(&choices[0], "index")? != 0 {
            return fail("Expected one assistant stream choice");
        }
        let choice = &choices[0];
        if value.get("usage").is_none_or(Value::is_null)
            && let Some(usage) = choice.get("usage").filter(|v| !v.is_null())
        {
            self.usage(usage)?;
        }
        let delta = choice.get("delta").ok_or("Missing assistant delta")?;
        if !delta.is_object() {
            return fail("Malformed assistant delta");
        }
        let has_content = [
            "content",
            "tool_calls",
            "reasoning_content",
            "reasoning",
            "reasoning_text",
            "reasoning_details",
        ]
        .iter()
        .any(|k| {
            delta
                .get(k)
                .is_some_and(|v| !v.is_null() && v != &json!("") && v != &json!([]))
        });
        if self.finish.is_some()
            && (has_content || choice.get("finish_reason").is_some_and(|v| !v.is_null()))
        {
            return fail("Assistant data after finish reason");
        }
        if let Some(role) = optional_text(delta, "role")?
            && role != "assistant"
        {
            return fail("Unexpected streaming role");
        }
        if let Some(text) = optional_text(delta, "content")?
            && !text.is_empty()
        {
            append(&mut self.text, text, MAX_CONTENT)?;
            emit(Delta::Text(text.into()))?;
        }
        // Pi chooses one alias to avoid duplicating providers that send both.
        for field in REASONING_FIELDS {
            if let Some(text) = optional_text(delta, field)?
                && !text.is_empty()
            {
                if self
                    .reasoning_field
                    .as_ref()
                    .is_some_and(|old| old != field)
                {
                    return fail("Inconsistent reasoning field");
                }
                self.reasoning_field = Some(field.into());
                append(&mut self.reasoning, text, MAX_CONTENT)?;
                emit(Delta::Reasoning(text.into()))?;
                break;
            }
        }
        if let Some(details) = delta.get("reasoning_details").filter(|v| !v.is_null()) {
            let details = details
                .as_array()
                .ok_or("Malformed reasoning replay data")?;
            for detail in details {
                if !detail.is_object() {
                    return fail("Malformed reasoning replay entry");
                }
                self.details_bytes = self
                    .details_bytes
                    .saturating_add(serde_json::to_vec(detail)?.len());
                if self.details_bytes > MAX_CONTENT {
                    return fail("Reasoning replay data too large");
                }
                // Text/summary deltas with the same identity concatenate; opaque
                // encrypted signatures remain discrete provider replay records.
                let kind = detail
                    .get("type")
                    .and_then(Value::as_str)
                    .ok_or("Missing reasoning type")?;
                let field = match kind {
                    "reasoning.text" => Some("text"),
                    "reasoning.summary" => Some("summary"),
                    "reasoning.encrypted" => None,
                    _ => return fail("Unsupported reasoning replay type"),
                };
                let content = field.unwrap_or("data");
                if detail.get(content).and_then(Value::as_str).is_none() {
                    return fail("Missing reasoning replay content");
                }
                let mut merged = false;
                if let Some(field) = field
                    && let Some(last) = self.details.last_mut()
                    && ["type", "id", "format", "index", "signature"]
                        .iter()
                        .all(|k| {
                            last.get(k)
                                .is_none_or(|old| detail.get(k).is_none_or(|new| old == new))
                        })
                    && let (Some(Value::String(old)), Some(new)) = (
                        last.get_mut(field),
                        detail.get(field).and_then(Value::as_str),
                    )
                {
                    append(old, new, MAX_CONTENT)?;
                    for key in ["id", "format", "index", "signature"] {
                        if last.get(key).is_none()
                            && let Some(value) = detail.get(key)
                        {
                            last[key] = value.clone();
                        }
                    }
                    merged = true;
                }
                if !merged {
                    self.details.push(detail.clone());
                }
            }
        }
        if let Some(calls) = delta.get("tool_calls").filter(|v| !v.is_null()) {
            let calls = calls.as_array().ok_or("Malformed tool deltas")?;
            if calls.len() > MAX_TOOLS {
                return fail("Too many tool calls");
            }
            for delta in calls {
                let index = delta
                    .get("index")
                    .and_then(Value::as_u64)
                    .filter(|v| *v < MAX_TOOLS as u64)
                    .ok_or("Invalid tool delta index")? as usize;
                if let Some(kind) = optional_text(delta, "type")?
                    && kind != "function"
                {
                    return fail("Only function tools are supported");
                }
                let call = self.calls.entry(index).or_default();
                if let Some(id) = optional_text(delta, "id")? {
                    if !call.id.is_empty() && call.id != id {
                        return fail("Tool ID changed during streaming");
                    }
                    if !call_id(id) {
                        return fail("Invalid tool ID");
                    }
                    call.id = id.into();
                }
                if let Some(function) = delta.get("function").filter(|v| !v.is_null()) {
                    if !function.is_object() {
                        return fail("Malformed tool function");
                    }
                    if let Some(name) = optional_text(function, "name")? {
                        if !call.name.is_empty() && call.name != name {
                            return fail("Tool name changed during streaming");
                        }
                        if !identifier(name) {
                            return fail("Invalid tool name");
                        }
                        call.name = name.into();
                    }
                    if let Some(arguments) = optional_text(function, "arguments")? {
                        append(&mut call.arguments, arguments, MAX_ARGUMENTS)?;
                        emit(Delta::Tool {
                            index,
                            arguments: arguments.into(),
                        })?;
                    }
                }
            }
        }
        if let Some(finish) = optional_text(choice, "finish_reason")? {
            self.finish = Some(match finish {
                "stop" => Finish::Stop,
                "tool_calls" => Finish::ToolCalls,
                "length" => Finish::Length,
                _ => return fail("Provider response was filtered, aborted or unsupported"),
            });
        }
        Ok(())
    }
    fn usage(&mut self, usage: &Value) -> Result<()> {
        if !usage.is_object() {
            return fail("Malformed stream token usage");
        }
        let details = self.usage.details.get_or_insert_with(UsageDetails::default);
        let optional = |value: &Value, key: &str| -> Result<Option<u64>> {
            value
                .get(key)
                .filter(|v| !v.is_null())
                .map(|v| {
                    v.as_u64()
                        .ok_or_else(|| std::io::Error::other("Malformed token usage").into())
                })
                .transpose()
        };
        if let Some(value) = optional(usage, "prompt_tokens")? {
            self.usage.input = value;
            details.input_reported = true;
        }
        if let Some(value) = optional(usage, "completion_tokens")? {
            self.usage.output = value;
            details.output_reported = true;
        }
        let nested = &usage["prompt_tokens_details"];
        if !nested.is_null() && !nested.is_object() {
            return fail("Malformed prompt token details");
        }
        let read = if let Some(value) = optional(nested, "cached_tokens")? {
            Some(value)
        } else if let Some(value) = optional(usage, "prompt_cache_hit_tokens")? {
            Some(value)
        } else {
            optional(usage, "cached_tokens")?
        };
        if let Some(value) = read {
            self.usage.cached = value;
            details.cache_read_reported = true;
        }
        if let Some(value) = optional(nested, "cache_write_tokens")? {
            details.cache_write = value;
            details.cache_write_reported = true;
        }
        self.usage.reported = Some(details.input_reported && details.output_reported);
        Ok(())
    }
    fn finish(&mut self) -> Result<Assistant> {
        let finish = self
            .finish
            .ok_or("Assistant stream ended without finish_reason")?;
        for (expected, index) in self.calls.keys().enumerate() {
            if *index != expected {
                return fail("Missing tool call index");
            }
        }
        let assistant = Assistant {
            text: std::mem::take(&mut self.text),
            reasoning: std::mem::take(&mut self.reasoning),
            reasoning_field: self.reasoning_field.take(),
            reasoning_details: std::mem::take(&mut self.details),
            calls: std::mem::take(&mut self.calls)
                .into_values()
                .map(|call| ToolCall {
                    id: call.id,
                    name: call.name,
                    arguments: call.arguments,
                })
                .collect(),
            finish,
            usage: std::mem::take(&mut self.usage),
            response_model: self.model.take(),
        };
        if let Err(error) = assistant.validate() {
            self.text = assistant.text;
            self.reasoning = assistant.reasoning;
            self.reasoning_field = assistant.reasoning_field;
            self.details = assistant.reasoning_details;
            self.calls = assistant
                .calls
                .into_iter()
                .enumerate()
                .map(|(index, call)| {
                    (
                        index,
                        PartialCall {
                            id: call.id,
                            name: call.name,
                            arguments: call.arguments,
                        },
                    )
                })
                .collect();
            self.usage = assistant.usage;
            self.model = assistant.response_model;
            return Err(error);
        }
        Ok(assistant)
    }
}

// SSE physical lines accept CR, LF and CRLF, including UTF-8 split across reads.
fn line(
    reader: &mut impl BufRead,
    remaining: &mut u64,
    skip_lf: &mut bool,
) -> Result<Option<Vec<u8>>> {
    let mut line = Vec::new();
    loop {
        let buffer = reader
            .fill_buf()
            .map_err(|error| failure::ReadFailure(error.kind()))?;
        if buffer.is_empty() {
            return Ok((!line.is_empty()).then_some(line));
        }
        if *skip_lf {
            *skip_lf = false;
            if buffer[0] == b'\n' {
                reader.consume(1);
                *remaining = remaining
                    .checked_sub(1)
                    .ok_or("Assistant stream too large")?;
                continue;
            }
        }
        let end = buffer.iter().position(|b| *b == b'\r' || *b == b'\n');
        let take = end.unwrap_or(buffer.len());
        if line.len().saturating_add(take) > MAX_EVENT {
            return fail("Assistant SSE line too large");
        }
        line.extend_from_slice(&buffer[..take]);
        let used = take + usize::from(end.is_some());
        *remaining = remaining
            .checked_sub(used as u64)
            .ok_or("Assistant stream too large")?;
        if let Some(end) = end {
            *skip_lf = buffer[end] == b'\r';
        }
        reader.consume(used);
        if end.is_some() {
            return Ok(Some(line));
        }
    }
}
pub fn parse_stream(
    reader: impl Read,
    emit: &mut dyn FnMut(Delta) -> Result<()>,
) -> Result<Assistant> {
    parse_stream_with_failure(reader, emit).map_err(|failure| failure.error)
}

/// As `parse_stream`, with accepted partial deltas available on failure.
/// Successful replies move their buffers; snapshots do not clone the stream.
pub fn parse_stream_with_failure(
    reader: impl Read,
    emit: &mut dyn FnMut(Delta) -> Result<()>,
) -> std::result::Result<Assistant, Box<StreamFailure>> {
    let mut state = State {
        usage: Usage {
            reported: Some(false),
            ..Usage::default()
        },
        ..State::default()
    };
    let mut consumer_failed = false;
    let mut kind = StreamFailureKind::Protocol;
    let result = read_events(
        reader,
        &mut state,
        &mut |delta| emit(delta).inspect_err(|_| consumer_failed = true),
        &mut kind,
    )
    .and_then(|()| state.finish());
    result.map_err(|mut error| {
        kind = if consumer_failed {
            StreamFailureKind::Consumer
        } else if error.is::<ContextOverflow>() {
            StreamFailureKind::ContextOverflow
        } else if let Some(provider) = error.downcast_ref::<failure::ProviderFailure>() {
            StreamFailureKind::Provider {
                retryable: provider.0,
            }
        } else if let Some(read) = error.downcast_ref::<failure::ReadFailure>() {
            let read_kind = read.0;
            error = std::io::Error::other("Assistant stream read failed").into();
            StreamFailureKind::Read(read_kind)
        } else {
            kind
        };
        Box::new(StreamFailure {
            partial: state.partial(),
            kind,
            error,
        })
    })
}

fn read_events(
    reader: impl Read,
    state: &mut State,
    emit: &mut dyn FnMut(Delta) -> Result<()>,
    failure_kind: &mut StreamFailureKind,
) -> Result<()> {
    let mut reader = BufReader::new(reader);
    let mut remaining = MAX_STREAM;
    let mut skip_lf = false;
    let mut data = String::new();
    let mut error_event = false;
    let mut first = true;
    while let Some(bytes) = line(&mut reader, &mut remaining, &mut skip_lf)? {
        let line = std::str::from_utf8(&bytes).map_err(|_| "Invalid stream UTF-8")?;
        let line = if first {
            first = false;
            line.trim_start_matches('\u{feff}')
        } else {
            line
        };
        if line.is_empty() {
            if error_event {
                let value = strict_json::parse(data.as_bytes()).ok();
                return if value.as_ref().is_some_and(|value| {
                    value.is_object() && context_overflow(value.get("error").unwrap_or(value))
                }) {
                    Err(ContextOverflow.into())
                } else {
                    Err(
                        failure::ProviderFailure(value.as_ref().is_some_and(|value| {
                            crate::retry::classify_provider_error(value, false)
                                == ReplyFailureKind::Transient
                        }))
                        .into(),
                    )
                };
            }
            if data.is_empty() {
                continue;
            }
            let event = data.strip_suffix('\n').unwrap_or(&data);
            if event == "[DONE]" {
                return Ok(());
            }
            state.chunk(strict_json::parse(event.as_bytes())?, emit)?;
            data.clear();
        } else if !line.starts_with(':') {
            let (field, value) = line.split_once(':').unwrap_or((line, ""));
            let value = value.strip_prefix(' ').unwrap_or(value);
            if field == "data" {
                append(&mut data, value, MAX_EVENT)?;
                append(&mut data, "\n", MAX_EVENT)?;
            }
            if field == "event" {
                error_event = value == "error";
            }
        }
    }
    // A nonempty final event lacking its blank-line delimiter is incomplete.
    if !data.is_empty() || error_event {
        *failure_kind = StreamFailureKind::Incomplete;
        return fail("Incomplete assistant SSE event");
    }
    if state.finish.is_none() {
        *failure_kind = StreamFailureKind::Incomplete;
    }
    Ok(())
}
