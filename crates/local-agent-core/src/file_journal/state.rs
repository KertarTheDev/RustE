use super::{Binding, Entry, Pending, Record};
use crate::{
    Result,
    chat::Finish,
    fail,
    harness::{ContextMessage, Event, compaction_cuts, summary_wire, validate_call},
};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct State {
    pub format: u32,
    pub binding: Binding,
    pub session: String,
    pub entries: BTreeMap<String, Entry>,
    pub order: Vec<String>,
    pub leaf: Option<String>,
    pub name: Option<String>,
    started: BTreeSet<(String, String)>,
    seen: BTreeSet<String>,
}
impl State {
    pub fn new(binding: Binding, session: String, format: u32) -> Self {
        let seen = BTreeSet::from([session.clone()]);
        Self {
            format,
            binding,
            session,
            entries: BTreeMap::new(),
            order: vec![],
            leaf: None,
            name: None,
            started: BTreeSet::new(),
            seen,
        }
    }
    pub fn validate_id(&self, id: &str) -> Result<()> {
        if self.seen.contains(id) {
            return fail("Duplicate journal content ID");
        }
        Ok(())
    }
    fn path(&self) -> Result<Vec<&Entry>> {
        let mut path = Vec::new();
        let mut current = self.leaf.as_ref();
        while let Some(id) = current {
            let entry = self.entries.get(id).ok_or("Missing journal ancestor")?;
            path.push(entry);
            current = entry.parent.as_ref();
            if path.len() > self.entries.len() {
                return fail("Invalid journal ancestry");
            }
        }
        path.reverse();
        Ok(path)
    }
    pub fn pending(&self) -> Result<Vec<Pending>> {
        let mut tail = Vec::new();
        let mut current = self.leaf.as_ref();
        while let Some(id) = current {
            let entry = self.entries.get(id).ok_or("Missing journal ancestor")?;
            tail.push(entry);
            current = entry.parent.as_ref();
            if matches!(
                entry.event,
                Event::User { .. } | Event::Assistant { .. } | Event::Compaction { .. }
            ) {
                break;
            }
        }
        let mut pending: Vec<Pending> = Vec::new();
        for entry in tail.into_iter().rev() {
            match &entry.event {
                Event::Assistant { message } => {
                    pending.extend(message.calls.iter().cloned().map(|call| {
                        let may_have_completed =
                            self.started.contains(&(entry.id.clone(), call.id.clone()));
                        Pending {
                            intent: entry.id.clone(),
                            call,
                            started: false,
                            may_have_completed,
                        }
                    }))
                }
                Event::ToolStarted { call_id } => {
                    let call = pending
                        .iter_mut()
                        .find(|p| &p.call.id == call_id)
                        .ok_or("Orphaned tool start")?;
                    call.started = true;
                    call.may_have_completed = true;
                }
                Event::ToolResult { call_id, .. } => {
                    let index = pending
                        .iter()
                        .position(|p| &p.call.id == call_id)
                        .ok_or("Orphaned tool result")?;
                    pending.remove(index);
                }
                _ => {}
            }
        }
        Ok(pending)
    }
    pub fn context(&self) -> Result<Vec<ContextMessage>> {
        let path = self.path()?;
        let compacted = path
            .iter()
            .enumerate()
            .rfind(|(_, e)| matches!(e.event, Event::Compaction { .. }));
        let mut start = 0;
        let mut result = Vec::new();
        let mut retained = None;
        if let Some((at, entry)) = compacted {
            let Event::Compaction {
                summary,
                first_kept,
                request,
                ..
            } = &entry.event
            else {
                unreachable!()
            };
            start = if first_kept.is_empty() {
                at + 1
            } else {
                path[..at]
                    .iter()
                    .position(|e| &e.id == first_kept)
                    .ok_or("Missing retained compaction ancestor")?
            };
            result.push(ContextMessage {
                entry_id: entry.id.clone(),
                wire: summary_wire(summary, request.is_some()),
                usage: None,
                request_id: None,
            });
            if let Some(id) = request {
                let source = self
                    .entries
                    .get(id)
                    .ok_or("Missing original compacted request")?;
                let Event::User { text } = &source.event else {
                    return fail("Compaction request is not a human event");
                };
                result.push(ContextMessage {
                    entry_id: entry.id.clone(),
                    wire: json!({"role":"user","content":text}),
                    usage: None,
                    request_id: Some(id.clone()),
                });
                retained = Some(id);
            }
        }
        let compacted_at = compacted.map(|(index, _)| index);
        for (index, entry) in path.iter().enumerate().skip(start) {
            let (wire, request_id, usage) = match &entry.event {
                Event::User { text } if retained != Some(&entry.id) => (
                    json!({"role":"user","content":text}),
                    Some(entry.id.clone()),
                    None,
                ),
                Event::Assistant { message }
                    if message.finish != Finish::Length || !message.calls.is_empty() =>
                {
                    (
                        message.wire(),
                        None,
                        compacted_at
                            .filter(|at| index <= *at)
                            .is_none()
                            .then(|| message.usage.clone()),
                    )
                }
                Event::ToolResult {
                    call_id,
                    result,
                    is_error,
                    ..
                } => (
                    json!({"role":"tool","tool_call_id":call_id,"content":json!({"is_error":is_error,"result":result}).to_string()}),
                    None,
                    None,
                ),
                _ => continue,
            };
            result.push(ContextMessage {
                entry_id: entry.id.clone(),
                wire,
                usage,
                request_id,
            });
        }
        Ok(result)
    }
    pub fn validate(&self, record: &Record) -> Result<()> {
        match record {
            Record::Upgrade { version } => {
                if self.format != 1 || *version != 2 {
                    return fail("Invalid journal format transition; original file retained");
                }
            }
            Record::Header { .. } => return fail("A journal cannot contain a second header"),
            Record::Branch { leaf } => {
                if !self.entries.contains_key(leaf) {
                    return fail("Branch target is not a journal event");
                }
            }
            Record::Name { name } => {
                if name
                    .as_ref()
                    .is_some_and(|n| n.is_empty() || n.len() > 4096)
                {
                    return fail("Invalid journal display name");
                }
            }
            Record::Event { parent, event, .. } => {
                if parent != &self.leaf {
                    return fail("Journal event has an unexpected parent");
                }
                let pending = self.pending()?;
                match event {
                    Event::User { text } => {
                        if !pending.is_empty() {
                            return fail("Human message splits pending tool results");
                        }
                        if text.trim().is_empty() || text.len() > 1024 * 1024 {
                            return fail("Invalid journal human message");
                        }
                    }
                    Event::Assistant { message } => {
                        if !pending.is_empty() {
                            return fail("Assistant message splits pending tool results");
                        }
                        message.validate()?;
                    }
                    Event::ReplyFailed {
                        attempt,
                        reason,
                        failure,
                        ..
                    } => {
                        if !pending.is_empty() || *attempt == 0 || reason.len() > 4096 {
                            return fail("Invalid failed reply or pending tool boundary");
                        }
                        failure.validate()?;
                    }
                    Event::ToolStarted { call_id } => {
                        let call = pending
                            .iter()
                            .find(|p| &p.call.id == call_id)
                            .ok_or("Tool start has no pending intent")?;
                        if call.started || call.may_have_completed {
                            return fail("Tool intent already started on a retained branch");
                        }
                        let Event::Assistant { message } = &self.entries[&call.intent].event else {
                            return fail("Invalid pending intent");
                        };
                        if message.finish == Finish::Length {
                            return fail("Truncated tool intent cannot execute");
                        }
                        validate_call(&self.binding.tools, &call.call)?;
                    }
                    Event::ToolResult {
                        call_id,
                        name,
                        is_error,
                        ..
                    } => {
                        let call = pending
                            .iter()
                            .find(|p| &p.call.id == call_id)
                            .ok_or("Tool result has no pending intent")?;
                        if &call.call.name != name || (!is_error && !call.started) {
                            return fail("Invalid tool result correlation or execution state");
                        }
                    }
                    Event::Interrupted { reason } => {
                        if reason.len() > 4096 {
                            return fail("Journal interruption reason is too large");
                        }
                    }
                    Event::Compaction {
                        summary,
                        first_kept,
                        request,
                        usage,
                        ..
                    } => {
                        if !pending.is_empty()
                            || summary.trim().is_empty()
                            || summary.len() > 4 * 1024 * 1024
                            || usage
                                .as_ref()
                                .is_some_and(|reports| reports.is_empty() || reports.len() > 10000)
                        {
                            return fail("Invalid journal compaction");
                        }
                        if let Some(reports) = usage {
                            for report in reports {
                                report.validate()?;
                            }
                        }
                        let current = self.context()?;
                        let cut = if first_kept.is_empty() {
                            current.len()
                        } else {
                            current
                                .iter()
                                .position(|m| &m.entry_id == first_kept)
                                .ok_or("Compaction boundary is not in context")?
                        };
                        if !compaction_cuts(&current).contains(&cut) {
                            return fail("Compaction splits a source event or tool batch");
                        }
                        let expected = current
                            .iter()
                            .enumerate()
                            .rev()
                            .find(|(_, m)| m.request_id.is_some())
                            .filter(|(index, _)| *index < cut)
                            .and_then(|(_, m)| m.request_id.as_ref());
                        if expected != request.as_ref() {
                            return fail("Compaction must retain the exact original human request");
                        }
                    }
                }
            }
        }
        Ok(())
    }
    pub fn apply(&mut self, id: String, record: Record) -> Result<()> {
        match record {
            Record::Upgrade { version } => self.format = version,
            Record::Event {
                parent,
                at_ns,
                event,
            } => {
                if let Event::ToolStarted { call_id } = &event {
                    // validate already established this exact original intent.
                    let pending = self.pending()?;
                    let p = pending
                        .iter()
                        .find(|p| &p.call.id == call_id)
                        .ok_or("Missing validated execution intent")?;
                    self.started.insert((p.intent.clone(), call_id.clone()));
                }
                self.leaf = Some(id.clone());
                self.order.push(id.clone());
                self.entries.insert(
                    id.clone(),
                    Entry {
                        id: id.clone(),
                        parent,
                        at_ns,
                        event,
                    },
                );
            }
            Record::Branch { leaf } => self.leaf = Some(leaf),
            Record::Name { name } => self.name = name,
            Record::Header { .. } => {}
        }
        self.seen.insert(id);
        Ok(())
    }
}
