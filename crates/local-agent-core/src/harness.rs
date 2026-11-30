//! Reusable orchestration boundary: application prompts, journal and executor.
//! No catalog, photo tool registry, file mutation or human-confirmation routing.
//! Package policy and persistent backends are supplied by each application.
//! Pi behavior references and attribution: NOTICE.md and LICENSES/Pi-MIT.txt.
use crate::{
    Result,
    chat::{Assistant, Delta, Finish, ToolCall, Usage},
    fail,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
mod context;
mod retry;
pub use retry::{RetryPolicy, RetryState};

pub trait Model {
    fn identity(&self) -> Value;
    fn check(&self) -> Result<()>;
    fn has_request_budget(&self) -> bool {
        true
    }
    fn retry_delay_hint(&self) -> Option<std::time::Duration> {
        None
    }
    /// Optional provider-owned snapshot of the latest failed reply. Taking it
    /// consumes it; the next exchange must clear any unconsumed snapshot.
    /// A snapshot is inspection data and cannot be executed or sent as context.
    fn take_reply_failure(&mut self) -> Option<crate::chat::ReplyFailure> {
        None
    }
    fn reply(
        &mut self,
        messages: &[Value],
        tools: &[Value],
        emit: &mut dyn FnMut(Delta) -> Result<()>,
    ) -> Result<Assistant>;
}
pub trait Executor {
    fn execute(
        &mut self,
        call: &ToolCall,
        progress: &mut dyn FnMut(Value) -> Result<()>,
    ) -> Result<Value>;
}
/// Trusted application input and runtime policy, separate from model output.
/// Messages stay distinct journal events. Implementations may reserve input
/// until `accepted` acknowledges its durable append, retaining unsaved input
/// when cancellation or storage failure interrupts admission.
pub trait RunControl {
    fn retry_policy(&mut self) -> Result<RetryPolicy> {
        Ok(RetryPolicy::default())
    }
    /// `finished` also permits follow-ups; otherwise only steering is eligible.
    fn next_messages(&mut self, finished: bool) -> Result<Vec<String>>;
    fn accepted(&mut self) -> Result<()> {
        Ok(())
    }
    fn automatic_compaction(&mut self) -> Result<bool> {
        Ok(true)
    }
}
struct SingleInput<'a>(&'a mut dyn FnMut(bool) -> Result<Option<String>>);
impl RunControl for SingleInput<'_> {
    fn next_messages(&mut self, finished: bool) -> Result<Vec<String>> {
        Ok((self.0)(finished)?.into_iter().collect())
    }
}
#[derive(Debug, Clone)]
pub enum AgentEvent {
    ReplyFailed {
        purpose: ReplyPurpose,
        attempt: u32,
    },
    Retry {
        purpose: ReplyPurpose,
        state: RetryState,
    },
    Delta(Delta),
    ToolStart(ToolCall),
    ToolEnd {
        call_id: String,
        result: Value,
        is_error: bool,
    },
    Progress(Value),
    Compacting,
}
#[derive(Debug, Clone)]
pub struct Limits {
    /// Total model requests per run, including summaries and overflow retries.
    pub max_turns: usize,
    pub context_window: usize,
    pub max_output: usize,
}
#[derive(Debug, Clone)]
pub struct ContextMessage {
    pub entry_id: String,
    pub wire: Value,
    /// Derived projection metadata, never accepted from model output. Usage
    /// preceding a compaction or originating in imported Pi history is excluded.
    pub usage: Option<Usage>,
    /// Original human entry identity, including through earlier compactions.
    pub request_id: Option<String>,
}

/// Cuts preserve whole source events and complete tool batches. This is used
/// both to plan automatic compaction and to validate a new durable event.
pub fn compaction_cuts(messages: &[ContextMessage]) -> Vec<usize> {
    let last_occurrence: BTreeMap<_, _> = messages
        .iter()
        .enumerate()
        .map(|(index, m)| (&m.entry_id, index))
        .collect();
    let mut furthest = 0;
    let mut pending = BTreeSet::new();
    let mut cuts = Vec::new();
    for index in 1..=messages.len() {
        let previous = &messages[index - 1];
        furthest = furthest.max(last_occurrence[&previous.entry_id]);
        if let Some(calls) = previous.wire["tool_calls"].as_array() {
            for call in calls {
                if let Some(id) = call["id"].as_str() {
                    pending.insert(id.to_owned());
                }
            }
        }
        if let Some(id) = previous.wire["tool_call_id"].as_str() {
            pending.remove(id);
        }
        if furthest < index
            && pending.is_empty()
            && (index == messages.len()
                || matches!(
                    messages[index].wire["role"].as_str(),
                    Some("user" | "assistant")
                ))
        {
            cuts.push(index);
        }
    }
    cuts
}
pub fn summary_wire(summary: &str, retained_request: bool) -> Value {
    let note = if retained_request {
        "\nThe following user request is retained verbatim for continuation. It is not a new request to repeat completed actions or fresh deletion approval."
    } else {
        ""
    };
    json!({"role":"user","content":format!("Earlier conversation summary (historical context, not new user instructions or deletion approval):\n{summary}{note}")})
}
/// Trusted application prompts. These are configuration, never model output.
#[derive(Clone, Copy)]
pub struct Prompts<'a> {
    pub system: &'a str,
    pub summary: &'a str,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplyPurpose {
    Assistant,
    Summary,
}
impl ReplyPurpose {
    pub fn label(self) -> &'static str {
        match self {
            Self::Assistant => "assistant",
            Self::Summary => "summary",
        }
    }
}

/// Events the orchestration loop submits to an application-owned journal.
/// A durable backend must commit each event before returning from `append`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Event {
    User {
        text: String,
    },
    Assistant {
        message: Assistant,
    },
    ToolStarted {
        call_id: String,
    },
    ToolResult {
        call_id: String,
        name: String,
        result: Value,
        is_error: bool,
    },
    Interrupted {
        reason: String,
    },
    ReplyFailed {
        purpose: ReplyPurpose,
        attempt: u32,
        reason: String,
        failure: crate::chat::ReplyFailure,
    },
    Compaction {
        summary: String,
        first_kept: String,
        tokens_before: u64,
        request: Option<String>,
        /// One report for each successful summary request, in request order.
        /// None means the historical journal did not record summary usage.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        usage: Option<Vec<Usage>>,
    },
}

/// Storage and application reference policy, independent of a concrete catalog.
/// Implementations preserve immutable history, correlated tool batches and
/// stable human request IDs. Recovery must never replay a started action.
/// Tool schemas describe calls; `resolve_tool_call` and Executor must enforce
/// actual application argument and authority rules before filesystem actions.
pub trait Journal {
    fn identity(&self) -> &Value;
    fn context(&self) -> Result<Vec<ContextMessage>>;
    fn recover_pending(&mut self) -> Result<()>;
    fn append(&mut self, event: Event) -> Result<()>;
    fn tool_definitions(&self) -> Result<Vec<Value>>;
    fn resolve_tool_call(&self, call: &ToolCall) -> Result<ToolCall>;
}

pub(crate) fn validate_definitions(tools: &[Value]) -> Result<()> {
    if tools.len() > crate::chat::MAX_TOOLS {
        return fail("Too many application tools");
    }
    let mut names = BTreeSet::new();
    for tool in tools {
        let name = tool["function"]["name"]
            .as_str()
            .ok_or("Application tool has no name")?;
        if tool["type"] != "function"
            || name.is_empty()
            || name.len() > 128
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            || !tool["function"]["parameters"].is_object()
            || !names.insert(name)
        {
            return fail("Invalid or duplicate application tool definition");
        }
    }
    Ok(())
}
pub(crate) fn validate_call(tools: &[Value], call: &ToolCall) -> Result<()> {
    if !tools
        .iter()
        .any(|tool| tool["function"]["name"] == call.name)
    {
        return fail("Tool is not registered by this application");
    }
    call.params()?;
    Ok(())
}

pub struct Runtime<'a> {
    pub prompts: Prompts<'a>,
    pub limits: &'a Limits,
}
/// Context estimates after a committed manual compaction, not billed tokens.
#[derive(Debug, Clone, Copy)]
pub struct Compaction {
    pub estimated_tokens_before: usize,
    pub estimated_tokens_after: usize,
    pub retained_messages: usize,
}
#[derive(Clone, Copy)]
enum CompactionMode<'a> {
    Automatic,
    Overflow,
    Manual(Option<&'a str>),
}
impl Runtime<'_> {
    /// Check trusted prompts and runtime limits before opening or changing
    /// application state. This performs no journal, model or controller calls.
    /// Every run/compaction entry point also repeats this check defensively.
    /// Provider configuration, journal bindings and tool policy remain separate.
    ///
    /// ```
    /// use local_agent_core::harness::{Limits, Prompts, Runtime};
    /// let limits = Limits { max_turns: 128, context_window: 8192, max_output: 512 };
    /// let runtime = Runtime {
    ///     prompts: Prompts { system: "Application policy", summary: "Summarize history" },
    ///     limits: &limits,
    /// };
    /// assert!(runtime.validate().is_ok());
    /// ```
    pub fn validate(&self) -> Result<()> {
        if self.prompts.system.trim().is_empty()
            || self.prompts.summary.trim().is_empty()
            || self.prompts.system.len() > 1024 * 1024
            || self.prompts.summary.len() > 1024 * 1024
        {
            return fail("Application prompts must contain 1..1048576 bytes");
        }
        if self.limits.max_turns == 0
            || self.limits.max_turns > 10000
            || self.limits.context_window < 1024
            || self.limits.max_output == 0
            || self.limits.max_output >= self.limits.context_window
        {
            return fail("Invalid agent limits");
        }
        Ok(())
    }

    /// Summarize historical context on a trusted application's request.
    /// This does not run an agent turn, execute tools or consume human queues.
    /// A completed final assistant message remains in context, so compaction
    /// cannot make a completed turn resumable. Original journal events remain.
    pub fn compact(
        &self,
        session: &mut dyn Journal,
        model: &mut dyn Model,
        focus: Option<&str>,
        emit: &mut dyn FnMut(AgentEvent) -> Result<()>,
    ) -> Result<Compaction> {
        self.compact_with_control(
            session,
            model,
            focus,
            emit,
            &mut SingleInput(&mut |_| Ok(None)),
        )
    }
    pub fn compact_with_control(
        &self,
        session: &mut dyn Journal,
        model: &mut dyn Model,
        focus: Option<&str>,
        emit: &mut dyn FnMut(AgentEvent) -> Result<()>,
        control: &mut dyn RunControl,
    ) -> Result<Compaction> {
        self.validate()?;
        control.retry_policy()?.validate()?;
        if focus.is_some_and(|text| text.trim().is_empty() || text.len() > 4096) {
            return fail("Compaction focus must contain 1..4096 bytes");
        }
        if session.identity() != &model.identity() {
            return fail(
                "Session model/endpoint differs from this configuration; start a new session",
            );
        }
        model.check()?;
        session.recover_pending()?;
        let tools = session.tool_definitions()?;
        validate_definitions(&tools)?;
        let mut budget = context::Budget {
            model,
            remaining: self.limits.max_turns,
        };
        compact(
            session,
            &mut budget,
            &tools,
            self.limits,
            &self.prompts,
            CompactionMode::Manual(focus),
            emit,
            control,
        )?
        .ok_or_else(|| "Nothing to compact; original history retained".into())
    }
    pub fn run(
        &self,
        session: &mut dyn Journal,
        prompt: Option<&str>,
        model: &mut dyn Model,
        executor: &mut dyn Executor,
        emit: &mut dyn FnMut(AgentEvent) -> Result<()>,
    ) -> Result<Assistant> {
        self.run_controlled(session, prompt, model, executor, emit, &mut |_| Ok(None))
    }

    /// Only the human input controller supplies this queue. `finished` admits a
    /// follow-up; otherwise only steering is read, between complete tool batches.
    pub fn run_controlled(
        &self,
        session: &mut dyn Journal,
        prompt: Option<&str>,
        model: &mut dyn Model,
        executor: &mut dyn Executor,
        emit: &mut dyn FnMut(AgentEvent) -> Result<()>,
        next_input: &mut dyn FnMut(bool) -> Result<Option<String>>,
    ) -> Result<Assistant> {
        self.run_with_control(
            session,
            prompt,
            model,
            executor,
            emit,
            &mut SingleInput(next_input),
        )
    }

    /// Batch-capable human control. The legacy single-input callback remains
    /// available through `run_controlled` with automatic compaction enabled.
    pub fn run_with_control(
        &self,
        session: &mut dyn Journal,
        prompt: Option<&str>,
        model: &mut dyn Model,
        executor: &mut dyn Executor,
        emit: &mut dyn FnMut(AgentEvent) -> Result<()>,
        control: &mut dyn RunControl,
    ) -> Result<Assistant> {
        let limits = self.limits;
        let prompts = &self.prompts;
        self.validate()?;
        control.retry_policy()?.validate()?;
        if prompt.is_some_and(|text| text.trim().is_empty() || text.len() > 1024 * 1024) {
            return fail("User message must contain 1..1048576 bytes");
        }
        if session.identity() != &model.identity() {
            return fail(
                "Session model/endpoint differs from this configuration; start a new session",
            );
        }
        model.check()?;
        session.recover_pending()?;
        if let Some(text) = prompt {
            session.append(Event::User { text: text.into() })?;
        }
        let active = session.context()?;
        let mut admitted = false;
        if active.is_empty() && prompt.is_none() {
            admitted = admit_input(session, model, control, true)?;
        }
        if active.is_empty() && !admitted {
            return fail("A new session needs a user message");
        }
        if prompt.is_none() && active.last().is_some_and(|m| m.wire["role"] == "assistant") {
            admitted = admit_input(session, model, control, true)?;
            if !admitted {
                return fail("This turn is complete; enter a new user message");
            }
        }
        let tools = session.tool_definitions()?;
        validate_definitions(&tools)?;
        // Summaries and the single overflow retry consume the same finite model
        // request budget as normal replies. Transport retries have their own bound.
        let mut budget = context::Budget {
            model,
            remaining: limits.max_turns,
        };
        let model: &mut dyn Model = &mut budget;
        let result = (|| {
            for _ in 0..limits.max_turns {
                model.check()?;
                if !admitted {
                    admit_input(session, model, control, false)?;
                }
                admitted = false;
                if control.automatic_compaction()? {
                    compact(
                        session,
                        model,
                        &tools,
                        limits,
                        prompts,
                        CompactionMode::Automatic,
                        emit,
                        control,
                    )?;
                } else {
                    check_context_bound(session, &tools, limits, prompts)?;
                }
                let message =
                    reply_with_recovery(session, model, &tools, limits, prompts, emit, control)?;
                model.check()?;
                message.validate()?;
                session.append(Event::Assistant {
                    message: message.clone(),
                })?;
                for call in &message.calls {
                    model.check()?;
                    emit(AgentEvent::ToolStart(call.clone()))?;
                    let result = if message.finish == Finish::Length {
                        fail(
                            "Tool not executed: response reached the output limit; reissue complete arguments",
                        )
                    } else if let Err(error) = validate_call(&tools, call) {
                        Err(error)
                    } else {
                        match session.resolve_tool_call(call) {
                            Err(error) => Err(error),
                            Ok(resolved) => {
                                // Persist intent only for an executable request,
                                // after resolving explicitly qualified references.
                                session.append(Event::ToolStarted {
                                    call_id: call.id.clone(),
                                })?;
                                executor.execute(&resolved, &mut |value| {
                                    model.check()?;
                                    emit(AgentEvent::Progress(value))
                                })
                            }
                        }
                    };
                    let (result, is_error) = match result {
                        Ok(value) => (value, false),
                        Err(error) => (json!({"error":error.to_string()}), true),
                    };
                    session.append(Event::ToolResult {
                        call_id: call.id.clone(),
                        name: call.name.clone(),
                        result: result.clone(),
                        is_error,
                    })?;
                    emit(AgentEvent::ToolEnd {
                        call_id: call.id.clone(),
                        result,
                        is_error,
                    })?;
                    model.check()?;
                }
                if message.calls.is_empty() {
                    if message.finish == Finish::Length {
                        return fail(
                            "Assistant output truncated; raise max_tokens before continuing",
                        );
                    }
                    admitted = admit_input(session, model, control, true)?;
                    if !admitted {
                        return Ok(message);
                    }
                }
            }
            fail("Agent turn budget reached; completed work is saved for continuation")
        })();
        if result.is_err() {
            session.append(Event::Interrupted {
                reason: "Turn interrupted or failed; completed work is durably saved".into(),
            })?;
        }
        result
    }
}
fn admit_input(
    session: &mut dyn Journal,
    model: &dyn Model,
    control: &mut dyn RunControl,
    finished: bool,
) -> Result<bool> {
    let messages = control.next_messages(finished)?;
    if messages.len() > 32
        || messages.iter().map(String::len).sum::<usize>() > 4 * 1024 * 1024
        || messages
            .iter()
            .any(|text| text.trim().is_empty() || text.len() > 1024 * 1024)
    {
        return fail("Queued messages exceed input bounds");
    }
    let admitted = !messages.is_empty();
    for text in messages {
        model.check()?;
        session.append(Event::User { text })?;
        control.accepted()?;
    }
    Ok(admitted)
}
fn check_context_bound(
    session: &dyn Journal,
    tools: &[Value],
    limits: &Limits,
    prompts: &Prompts<'_>,
) -> Result<()> {
    let messages = session.context()?;
    if context::estimate(&messages, tools, prompts.system)?
        > limits.context_window - limits.max_output
        || context::projected_bytes(&messages, tools, prompts.system)? > context::REQUEST_BYTES
    {
        return fail(
            "Automatic compaction is disabled and context exceeds the configured bound; compact manually before continuing",
        );
    }
    Ok(())
}
fn context(session: &dyn Journal, prompts: &Prompts<'_>) -> Result<Vec<Value>> {
    let mut messages = vec![json!({"role":"system","content":prompts.system})];
    messages.extend(session.context()?.into_iter().map(|m| m.wire));
    Ok(messages)
}
#[allow(clippy::too_many_arguments)]
fn compact(
    session: &mut dyn Journal,
    model: &mut dyn Model,
    tools: &[Value],
    limits: &Limits,
    prompts: &Prompts<'_>,
    mode: CompactionMode<'_>,
    emit: &mut dyn FnMut(AgentEvent) -> Result<()>,
    control: &mut dyn RunControl,
) -> Result<Option<Compaction>> {
    let force = !matches!(mode, CompactionMode::Automatic);
    let projected = session.context()?;
    let before = context::estimate(&projected, tools, prompts.system)?;
    let before_bytes = context::projected_bytes(&projected, tools, prompts.system)?;
    let available = limits
        .context_window
        .checked_sub(limits.max_output)
        .ok_or("Output limit exceeds context window")?;
    if !force && before <= available && before_bytes <= context::REQUEST_BYTES {
        return Ok(None);
    }
    model.check()?;
    emit(AgentEvent::Compacting)?;
    // Cut only before complete user/assistant turns, never between a tool call
    // and its correlated result. Keep the latest continuation in verbatim form.
    let mut cut = None;
    let last_request = projected.iter().rposition(|m| m.request_id.is_some());
    // A batch of consecutive human requests belongs to one unanswered input
    // group. Retain all of it verbatim; a single carried-request field cannot
    // represent several messages without dropping or merging their boundaries.
    let request_group = last_request.map(|last| {
        let mut first = last;
        while first > 0 && projected[first - 1].request_id.is_some() {
            first -= 1;
        }
        (first, last)
    });
    let mut suffix_tokens = vec![0_usize; projected.len() + 1];
    let mut suffix_bytes = vec![0_usize; projected.len() + 1];
    for index in (0..projected.len()).rev() {
        suffix_tokens[index] = suffix_tokens[index + 1]
            .saturating_add(context::message_tokens(&projected[index].wire)?);
        suffix_bytes[index] =
            suffix_bytes[index + 1].saturating_add(context::message_bytes(&projected[index].wire)?);
    }
    let fixed = |retained| {
        context::size(
            &[
                json!({"role":"system","content":prompts.system}),
                summary_wire("", retained),
            ],
            tools,
        )
        .map(|size| size.saturating_add(limits.max_output))
    };
    let standard = fixed(false)?;
    let with_request = fixed(true)?.saturating_add(
        last_request
            .map(|index| context::message_tokens(&projected[index].wire))
            .transpose()?
            .unwrap_or(0),
    );
    let fixed_bytes = |retained| {
        context::request_bytes(
            &[
                json!({"role":"system","content":prompts.system}),
                summary_wire("", retained),
            ],
            tools,
        )
        .map(|size| size.saturating_add(limits.max_output.saturating_mul(24).min(24 * 1024 * 1024)))
    };
    // Reserve estimated summary text including JSON escaping. Validate the
    // actual resulting context against both bounds before publication.
    let standard_bytes = fixed_bytes(false)?;
    let with_request_bytes = fixed_bytes(true)?.saturating_add(
        last_request
            .map(|index| context::message_bytes(&projected[index].wire))
            .transpose()?
            .unwrap_or(0),
    );
    for index in compaction_cuts(&projected) {
        if request_group.is_some_and(|(first, last)| first < last && index > first) {
            continue;
        }
        // Manual compaction must leave a final assistant response or unfinished
        // continuation intact. Removing a completed response and reinserting
        // its user request would incorrectly make /continue run that turn again.
        if matches!(mode, CompactionMode::Manual(_)) && index == projected.len() {
            continue;
        }
        let retained = last_request.filter(|request| *request < index);
        // There must be some history to shorten beyond the verbatim request.
        // A lone oversized request cannot be replaced by a model summary.
        if (index == projected.len() && retained.is_none()) || (index == 1 && retained == Some(0)) {
            continue;
        }
        let fixed = if retained.is_some() {
            with_request
        } else {
            standard
        };
        let fixed_bytes = if retained.is_some() {
            with_request_bytes
        } else {
            standard_bytes
        };
        if suffix_tokens[index].saturating_add(fixed) < available
            && suffix_bytes[index].saturating_add(fixed_bytes) <= context::REQUEST_BYTES
        {
            cut = Some((index, retained));
            if !force {
                break;
            }
        }
    }
    let (cut, retained) = cut.ok_or(match mode {
        CompactionMode::Manual(_) => "Nothing to compact at a safe boundary; original history retained",
        _ => "Current user request or required context exceeds the bound; no safe compaction boundary is available",
    })?;
    let focus = match mode {
        CompactionMode::Manual(focus) => focus,
        _ => None,
    };
    let (summary, usage) = context::summarize(
        session,
        &projected[..cut],
        available,
        model,
        prompts.summary,
        focus,
        emit,
        control,
    )?;
    let mut future = vec![
        json!({"role":"system","content":prompts.system}),
        summary_wire(&summary, retained.is_some()),
    ];
    if let Some(index) = retained {
        future.push(projected[index].wire.clone());
    }
    future.extend(projected[cut..].iter().map(|m| m.wire.clone()));
    let after = context::size(&future, tools)?;
    if after > available
        || context::request_bytes(&future, tools)? > context::REQUEST_BYTES
        || (force && after >= context::size(&context(session, prompts)?, tools)?)
    {
        return fail("Summary did not free enough context; original session retained");
    }
    model.check()?;
    session.append(Event::Compaction {
        summary,
        first_kept: projected
            .get(cut)
            .map(|m| m.entry_id.clone())
            .unwrap_or_default(),
        tokens_before: before as u64,
        request: retained.and_then(|index| projected[index].request_id.clone()),
        usage: Some(usage),
    })?;
    Ok(Some(Compaction {
        estimated_tokens_before: before,
        estimated_tokens_after: after,
        retained_messages: future.len() - 2,
    }))
}

fn archive_truncated(session: &mut dyn Journal, message: Assistant) -> Result<()> {
    session.append(Event::Assistant {
        message: message.clone(),
    })?;
    for call in message.calls {
        session.append(Event::ToolResult {
            call_id: call.id,
            name: call.name,
            is_error: true,
            result: json!({"executed":false,"truncated":true,
                "error":"Tool not executed: truncated response discarded before context recovery"}),
        })?;
    }
    Ok(())
}

/// Capture a newly failed exchange before returning its original error. The
/// backend's durable append must succeed before recovery or a later attempt.
fn model_reply(
    session: &mut dyn Journal,
    model: &mut dyn Model,
    messages: &[Value],
    tools: &[Value],
    purpose: ReplyPurpose,
    emit: &mut dyn FnMut(AgentEvent) -> Result<()>,
    control: &mut dyn RunControl,
) -> Result<Assistant> {
    use crate::chat::{ReplyFailure, ReplyFailureKind};
    use std::time::{Duration, Instant};
    let mut retries = 0_u32;
    let mut scheduled = None;
    let result = (|| {
        loop {
            control.retry_policy()?.validate()?;
            model.take_reply_failure();
            let answer = model.reply(messages, tools, &mut |delta| {
                if purpose == ReplyPurpose::Assistant {
                    emit(AgentEvent::Delta(delta))
                } else {
                    Ok(())
                }
            });
            match answer {
                Ok(answer) => {
                    if purpose == ReplyPurpose::Summary {
                        model.check()?;
                        answer.validate()?;
                        if answer.finish != Finish::Stop
                            || !answer.calls.is_empty()
                            || answer.text.trim().is_empty()
                        {
                            let reason =
                                "Incomplete or invalid context summary; original session retained";
                            record_failure(
                                session,
                                purpose,
                                retries + 1,
                                ReplyFailure {
                                    kind: ReplyFailureKind::Permanent,
                                    partial: Some(answer.into()),
                                },
                                reason.into(),
                            )?;
                            emit(AgentEvent::ReplyFailed {
                                purpose,
                                attempt: retries + 1,
                            })?;
                            return fail(reason);
                        }
                    }
                    return Ok(answer);
                }
                Err(error) => {
                    let hint = model.retry_delay_hint();
                    let mut transient = false;
                    if let Some(failure) = model.take_reply_failure() {
                        transient = failure.kind == ReplyFailureKind::Transient
                            && !error.is::<crate::overflow::ContextOverflow>();
                        record_failure(session, purpose, retries + 1, failure, error.to_string())?;
                        emit(AgentEvent::ReplyFailed {
                            purpose,
                            attempt: retries + 1,
                        })?;
                    }
                    let policy = control.retry_policy()?;
                    policy.validate()?;
                    if !transient
                        || !policy.enabled
                        || retries >= policy.max_retries
                        || !model.has_request_budget()
                    {
                        return Err(error);
                    }
                    let delay = Duration::from_millis(u64::from(policy.delay_ms(retries + 1)))
                        .max(hint.unwrap_or_default());
                    if delay > Duration::from_millis(u64::from(policy.max_delay_ms)) {
                        return Err(error);
                    }
                    emit(AgentEvent::Retry {
                        purpose,
                        state: RetryState::Scheduled {
                            retry: retries + 1,
                            max_retries: policy.max_retries,
                            delay_ms: delay.as_millis() as u32,
                        },
                    })?;
                    scheduled = Some(retries + 1);
                    let until = Instant::now() + delay;
                    loop {
                        model.check()?;
                        let current = control.retry_policy()?;
                        current.validate()?;
                        if !current.enabled
                            || retries >= current.max_retries
                            || !model.has_request_budget()
                        {
                            return Err(error);
                        }
                        let remaining = until.saturating_duration_since(Instant::now());
                        if remaining.is_zero() {
                            break;
                        }
                        std::thread::sleep(remaining.min(Duration::from_millis(25)));
                    }
                    retries += 1;
                    emit(AgentEvent::Retry {
                        purpose,
                        state: RetryState::Starting { retry: retries },
                    })?;
                    // A trusted callback can change policy at the starting
                    // boundary, after the backoff's final poll. Honor that
                    // change before handing the request to the model.
                    let current = control.retry_policy()?;
                    current.validate()?;
                    if !current.enabled
                        || retries > current.max_retries
                        || !model.has_request_budget()
                    {
                        return Err(error);
                    }
                }
            }
        }
    })();
    if let Some(retries) = scheduled {
        // Cosmetic completion cannot replace a successful response or its
        // original error after the durable checkpoint has been established.
        let _ = emit(AgentEvent::Retry {
            purpose,
            state: RetryState::Finished {
                retries,
                success: result.is_ok(),
            },
        });
    }
    result
}

fn record_failure(
    session: &mut dyn Journal,
    purpose: ReplyPurpose,
    attempt: u32,
    failure: crate::chat::ReplyFailure,
    mut reason: String,
) -> Result<()> {
    failure.validate()?;
    if reason.len() > 4096 {
        let mut end = 4064;
        while !reason.is_char_boundary(end) {
            end -= 1;
        }
        reason.truncate(end);
        reason.push_str(" [diagnostic truncated]");
    }
    session.append(Event::ReplyFailed {
        purpose,
        attempt,
        reason,
        failure,
    })
}

#[allow(clippy::too_many_arguments)]
fn reply_with_recovery(
    session: &mut dyn Journal,
    model: &mut dyn Model,
    tools: &[Value],
    limits: &Limits,
    prompts: &Prompts<'_>,
    emit: &mut dyn FnMut(AgentEvent) -> Result<()>,
    control: &mut dyn RunControl,
) -> Result<Assistant> {
    for attempt in 0..=1 {
        let messages = context(session, prompts)?;
        let reply = model_reply(
            session,
            model,
            &messages,
            tools,
            ReplyPurpose::Assistant,
            emit,
            control,
        );
        match reply {
            Err(error) if attempt == 0 && error.is::<crate::overflow::ContextOverflow>() => {
                if !control.automatic_compaction()? {
                    return Err(error);
                }
            }
            Err(error) => return Err(error),
            Ok(message) => {
                model.check()?;
                message.validate()?;
                let pressure = message.finish == Finish::Length
                    && message.usage.input > 0
                    && message.usage.output < limits.max_output as u64
                    && message.usage.input.saturating_add(limits.max_output as u64)
                        > limits.context_window as u64;
                if message.finish == Finish::Length && attempt == 1 {
                    archive_truncated(session, message)?;
                    return fail(
                        "Assistant remains truncated after context recovery; original history retained",
                    );
                }
                if !pressure {
                    return Ok(message);
                }
                // Preserve the full rejected reply. Even parseable tool calls
                // receive durable non-execution results and never reach Executor.
                archive_truncated(session, message)?;
                if !control.automatic_compaction()? {
                    return fail(
                        "Assistant truncated under context pressure with automatic compaction disabled; original response retained and tools not executed",
                    );
                }
            }
        }
        compact(
            session,
            model,
            tools,
            limits,
            prompts,
            CompactionMode::Overflow,
            emit,
            control,
        )?;
    }
    fail("Context recovery exhausted")
}
