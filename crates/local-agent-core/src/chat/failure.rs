//! Inspection of failed replies, kept separate from executable assistants.
use super::*;
use std::{fmt, io::ErrorKind};

/// A fragment may lack an ID/name, have a noncontiguous index or contain
/// incomplete JSON. It has no `params` or provider-context conversion method.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartialToolCall {
    pub index: usize,
    pub id: String,
    pub name: String,
    pub arguments: String,
}

/// Only accepted, decoded SSE deltas are represented. An unfinished physical
/// line/event is not interpreted as model content. This is inspection data;
/// even a recorded finish reason does not make a failed reply executable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartialReply {
    pub text: String,
    pub reasoning: String,
    pub reasoning_field: Option<String>,
    pub reasoning_details: Vec<Value>,
    pub calls: Vec<PartialToolCall>,
    pub finish: Option<Finish>,
    pub usage: Usage,
    pub response_model: Option<String>,
}
impl PartialReply {
    pub fn validate(&self) -> Result<()> {
        // Failed usage may be inconsistent (the reason a complete reply was
        // refused). Preserve its typed counters, never invent a valid report.
        if self.text.len() > MAX_CONTENT
            || self.reasoning.len() > MAX_CONTENT
            || self.calls.len() > MAX_TOOLS
            || self
                .reasoning_field
                .as_ref()
                .is_some_and(|field| !REASONING_FIELDS.contains(&field.as_str()))
            || self
                .response_model
                .as_ref()
                .is_some_and(|model| model.len() > 512 || model.chars().any(char::is_control))
            || self
                .reasoning_details
                .iter()
                .try_fold(0_usize, |sum, value| {
                    serde_json::to_vec(value).map(|bytes| sum.saturating_add(bytes.len()))
                })?
                > MAX_CONTENT
        {
            return fail("Invalid partial reply limits");
        }
        if self.usage.cost.is_some() {
            // A caller may preserve a valid previously calculated estimate.
            // Inconsistent raw counters remain inspectable only without one.
            self.usage.validate()?;
        }
        let mut previous = None;
        for call in &self.calls {
            if call.index >= MAX_TOOLS
                || previous.is_some_and(|index| index >= call.index)
                || (!call.id.is_empty() && !call_id(&call.id))
                || (!call.name.is_empty() && !identifier(&call.name))
                || call.arguments.len() > MAX_ARGUMENTS
            {
                return fail("Invalid partial tool fragment");
            }
            previous = Some(call.index);
        }
        Ok(())
    }
}

/// Classification from the parser's operation or bounded provider error fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamFailureKind {
    Read(ErrorKind),
    Incomplete,
    Protocol,
    ContextOverflow,
    Consumer,
    Provider { retryable: bool },
}

/// Trusted provider classification for the most recent failed reply. Stored
/// historical data never grants retry or tool-execution authority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplyFailureKind {
    Transient,
    Permanent,
    ContextOverflow,
    Cancelled,
    Consumer,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplyFailure {
    pub kind: ReplyFailureKind,
    pub partial: Option<PartialReply>,
}
impl ReplyFailure {
    pub fn validate(&self) -> Result<()> {
        if let Some(partial) = &self.partial {
            partial.validate()?;
        }
        Ok(())
    }
}
impl From<Assistant> for PartialReply {
    fn from(message: Assistant) -> Self {
        Self {
            text: message.text,
            reasoning: message.reasoning,
            reasoning_field: message.reasoning_field,
            reasoning_details: message.reasoning_details,
            calls: message
                .calls
                .into_iter()
                .enumerate()
                .map(|(index, call)| PartialToolCall {
                    index,
                    id: call.id,
                    name: call.name,
                    arguments: call.arguments,
                })
                .collect(),
            finish: Some(message.finish),
            usage: message.usage,
            response_model: message.response_model,
        }
    }
}

/// Carries the original error separately so existing typed-error callers can
/// retain their contract. Debug deliberately omits model text and tool data.
pub struct StreamFailure {
    pub partial: PartialReply,
    pub kind: StreamFailureKind,
    pub error: Box<dyn std::error::Error + Send + Sync>,
}
impl fmt::Debug for StreamFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StreamFailure")
            .field("kind", &self.kind)
            .finish_non_exhaustive()
    }
}
impl fmt::Display for StreamFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(f)
    }
}
impl std::error::Error for StreamFailure {}

/// Private marker keeps physical read errors distinct from parser or consumer
/// errors without retaining an underlying diagnostic that may include data.
#[derive(Debug)]
pub(super) struct ReadFailure(pub ErrorKind);
impl fmt::Display for ReadFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Assistant stream read failed")
    }
}
impl std::error::Error for ReadFailure {}

#[derive(Debug)]
pub(super) struct ProviderFailure(pub bool);
impl fmt::Display for ProviderFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Provider SSE error event")
    }
}
impl std::error::Error for ProviderFailure {}

impl State {
    pub(super) fn partial(self) -> PartialReply {
        PartialReply {
            text: self.text,
            reasoning: self.reasoning,
            reasoning_field: self.reasoning_field,
            reasoning_details: self.details,
            calls: self
                .calls
                .into_iter()
                .map(|(index, call)| PartialToolCall {
                    index,
                    id: call.id,
                    name: call.name,
                    arguments: call.arguments,
                })
                .collect(),
            finish: self.finish,
            usage: self.usage,
            response_model: self.model,
        }
    }
}
