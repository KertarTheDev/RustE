//! OpenAI-compatible HTTP/SSE provider with explicit transport configuration.
//! No photo codecs, catalog, filesystem tools, config discovery or downloads.
use local_agent_core::chat::{
    Assistant, Delta, MAX_STREAM, ReplyFailure, ReplyFailureKind, StreamFailureKind,
    parse_stream_with_failure,
};
use local_agent_core::harness::Model;
pub use local_agent_core::overflow::ContextOverflow;
pub use local_agent_core::{Result, fail};
use serde_json::{Value, json};
use std::io::{self, Read};
mod config;
mod error;
mod retry;
mod transport;
pub use config::{Config, parse_endpoint};
pub use error::TransportError;
pub use transport::{Cancellation, Client, is_lan};

// Ureq wraps its typed timeout/protocol errors in io::ErrorKind::Other. Retain
// only a safe category for the generic parser, never its underlying diagnostic.
struct StreamReader<R>(R);
impl<R: Read> Read for StreamReader<R> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        self.0.read(output).map_err(|error| {
            let kind = match error
                .get_ref()
                .and_then(|error| error.downcast_ref::<ureq::Error>())
            {
                Some(ureq::Error::Timeout(_)) => io::ErrorKind::TimedOut,
                Some(ureq::Error::Io(inner)) => inner.kind(),
                Some(_) => io::ErrorKind::InvalidData,
                None => error.kind(),
            };
            io::Error::new(kind, "Assistant transport read failed")
        })
    }
}
fn stream_kind(kind: StreamFailureKind) -> ReplyFailureKind {
    match kind {
        StreamFailureKind::Read(
            io::ErrorKind::TimedOut
            | io::ErrorKind::UnexpectedEof
            | io::ErrorKind::ConnectionReset
            | io::ErrorKind::ConnectionAborted
            | io::ErrorKind::BrokenPipe
            | io::ErrorKind::NotConnected
            | io::ErrorKind::Interrupted
            | io::ErrorKind::WouldBlock,
        )
        | StreamFailureKind::Incomplete
        | StreamFailureKind::Provider { retryable: true } => ReplyFailureKind::Transient,
        StreamFailureKind::ContextOverflow => ReplyFailureKind::ContextOverflow,
        StreamFailureKind::Consumer => ReplyFailureKind::Consumer,
        StreamFailureKind::Read(_)
        | StreamFailureKind::Protocol
        | StreamFailureKind::Provider { retryable: false } => ReplyFailureKind::Permanent,
    }
}

pub fn stream(
    client: &mut Client,
    messages: &[Value],
    tools: &[Value],
    emit: &mut dyn FnMut(Delta) -> Result<()>,
) -> Result<Assistant> {
    let payload = json!({"model":client.config().model,"messages":messages,"tools":tools,
        "max_tokens":client.config().max_tokens,"stream":true,"stream_options":{"include_usage":true}});
    let cancel = client.cancellation();
    let mut response = client.chat(&payload)?;
    let mime = response
        .headers()
        .get("content-type")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");
    if !mime
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .eq_ignore_ascii_case("text/event-stream")
    {
        client.failed(ReplyFailureKind::Permanent, None);
        return fail("Expected an SSE chat response");
    }
    let result = parse_stream_with_failure(
        StreamReader(
            response
                .body_mut()
                .with_config()
                .limit(MAX_STREAM + 1)
                .reader(),
        ),
        &mut |delta| {
            cancel.check()?;
            emit(delta)
        },
    );
    let mut message = match result {
        Ok(message) => {
            if let Err(error) = cancel.check() {
                client.reply_failure = Some(ReplyFailure {
                    kind: ReplyFailureKind::Cancelled,
                    partial: Some(message.into()),
                });
                return Err(error);
            }
            message
        }
        Err(failure) => {
            let cancelled = cancel.check();
            client.failed(
                if cancelled.is_err() {
                    ReplyFailureKind::Cancelled
                } else {
                    stream_kind(failure.kind)
                },
                Some(failure.partial),
            );
            cancelled?;
            return Err(failure.error);
        }
    };
    if let Err(error) = local_agent_core::pricing::annotate(
        &client.config().pricing,
        &client.config().model,
        message.response_model.as_deref(),
        &mut message.usage,
    )
    .and_then(|()| message.validate())
    {
        // Derived pricing is not original provider data and is not a valid
        // usage estimate on a failed reply. Preserve the original counters.
        message.usage.cost = None;
        client.reply_failure = Some(ReplyFailure {
            kind: ReplyFailureKind::Permanent,
            partial: Some(message.into()),
        });
        return Err(error);
    }
    Ok(message)
}

impl Client {
    pub fn stream(
        &mut self,
        messages: &[Value],
        tools: &[Value],
        emit: &mut dyn FnMut(Delta) -> Result<()>,
    ) -> Result<Assistant> {
        stream(self, messages, tools, emit)
    }
}
impl Model for Client {
    fn retry_delay_hint(&self) -> Option<std::time::Duration> {
        self.retry_delay.hint()
    }
    fn has_request_budget(&self) -> bool {
        self.config().request_limit == 0 || self.requests() < self.config().request_limit
    }
    fn identity(&self) -> Value {
        Client::identity(self)
    }
    fn check(&self) -> Result<()> {
        self.cancellation().check()
    }
    fn take_reply_failure(&mut self) -> Option<ReplyFailure> {
        Client::take_reply_failure(self)
    }
    fn reply(
        &mut self,
        messages: &[Value],
        tools: &[Value],
        emit: &mut dyn FnMut(Delta) -> Result<()>,
    ) -> Result<Assistant> {
        self.stream(messages, tools, emit)
    }
}
