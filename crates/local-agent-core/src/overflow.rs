//! Narrow error-based subset of Pi's overflow detection; see NOTICE.md and LICENSES/Pi-MIT.txt.
//! Unknown failures, byte-size errors and rate limits are never retry authority.
use serde_json::Value;

/// A recognized provider context rejection. No response text or credentials are
/// retained. Only the agent may compact and retry; transport never replays it.
#[derive(Debug)]
pub struct ContextOverflow;
impl std::fmt::Display for ContextOverflow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Provider rejected the conversation because it exceeds its context limit")
    }
}
impl std::error::Error for ContextOverflow {}

pub fn context_overflow(error: &Value) -> bool {
    let message = error
        .get("message")
        .and_then(Value::as_str)
        .or_else(|| error.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let codes: Vec<_> = ["code", "type"]
        .iter()
        .filter_map(|key| error.get(key).and_then(Value::as_str))
        .map(str::to_ascii_lowercase)
        .collect();
    // Exclusions take precedence even over an inconsistent context error code.
    if std::iter::once(&message).chain(&codes).any(|text| {
        [
            "rate limit",
            "rate_limit",
            "too many requests",
            "too_many_requests",
            "throttl",
            "quota",
            "tokens per minute",
            "authentication",
            "unauthorized",
            "invalid api key",
            "invalid_api_key",
            "service unavailable",
            "server_error",
        ]
        .iter()
        .any(|phrase| text.contains(phrase))
    }) {
        return false;
    }
    if codes.iter().any(|code| {
        matches!(
            code.as_str(),
            "context_length_exceeded"
                | "context_window_exceeded"
                | "model_context_window_exceeded"
                | "max_context_length_exceeded"
                | "context_overflow"
                | "prompt_too_long"
        )
    }) {
        return true;
    }
    [
        "prompt is too long",
        "input is too long for requested model",
        "exceeds the context window",
        "exceeds the available context size",
        "tokens to keep from the initial prompt is greater than the context length",
        "context window exceeds limit",
        "exceeded model token limit",
        "prompt too long; exceeded max context length",
        "prompt too long; exceeded context length",
        "model_context_window_exceeded",
        "context_length_exceeded",
        "reduce the length of the messages",
    ]
    .iter()
    .any(|phrase| message.contains(phrase))
        || (message.contains("maximum context length")
            && (message.contains("exceeds")
                || message.contains("requested")
                || message.contains("too large for model")))
        || (message.contains("input token count") && message.contains("exceeds the maximum"))
        || (message.contains("maximum prompt length") && message.contains("request contains"))
        || (message.contains("input length")
            && message.contains("exceeds the maximum allowed input length")
            && message.contains("tokens"))
        || (message.contains("input (")
            && message.contains("tokens) is longer than")
            && message.contains("context length"))
        || (message.contains("prompt token count") && message.contains("exceeds the limit"))
        || (message.contains("prompt has")
            && message.contains("tokens")
            && message.contains("but the configured context size is"))
        || message.contains("range of input length should be [1,")
}
