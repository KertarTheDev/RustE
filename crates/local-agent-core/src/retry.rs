//! Bounded provider-error classification, separate from retry authority/policy.
//! Pattern behavior derives from pinned Pi retry.ts; see LICENSES/Pi-reference.json.
use crate::chat::ReplyFailureKind;
use serde_json::Value;

pub const MAX_ERROR_BYTES: usize = 64 * 1024;
const LIMITS: &[&str] = &[
    "GoUsageLimitError",
    "FreeUsageLimitError",
    "Monthly usage limit reached",
    "available balance",
    "insufficient_quota",
    "out of budget",
    "quota exceeded",
    "billing",
];
const TRANSIENT: &[&str] = &[
    "overloaded",
    "rate.?limit",
    "too many requests",
    "429",
    "500",
    "502",
    "503",
    "504",
    "524",
    "service.?unavailable",
    "server.?error",
    "internal.?error",
    "provider.?returned.?error",
    "exceeded request buffer limit while retrying upstream",
    "network.?error",
    "connection.?error",
    "connection.?refused",
    "connection.?lost",
    "other side closed",
    "fetch failed",
    "getaddrinfo",
    "ENOTFOUND",
    "EAI_AGAIN",
    "upstream.?connect",
    "reset before headers",
    "socket hang up",
    "socket connection was closed",
    "time out",
    "timed out",
    "timeout",
    "terminated",
    "websocket.?closed",
    "websocket.?error",
    "ended without",
    "stream ended before message_stop",
    "stream ended before a terminal response event",
    "http2 request did not get a response",
    "retry delay",
    "you can retry your request",
    "try your request again",
    "please retry your request",
    "ResourceExhausted",
];
const AUTH: &[&str] = &[
    "authentication",
    "unauthorized",
    "forbidden",
    "authorization",
    "not authorized",
    "permission.?denied",
    "permission.?error",
    "access.?denied",
    "invalid.?api.?key",
    "invalid.?token",
    "expired.?token",
    "token.?expired",
];
// Provider codes commonly spell the same terminal account limits using
// underscores or camel case. Keep this extension out of the exact Pi matcher.
const LIMIT_ALIASES: &[&str] = &["insufficient.?quota", "out.?of.?budget", "quota.?exceeded"];
fn lower(unit: u16) -> u16 {
    if (u16::from(b'A')..=u16::from(b'Z')).contains(&unit) {
        unit + 32
    } else {
        unit
    }
}
// Pi's patterns use ASCII literals and optional single JS-regex dots. A dot
// consumes one UTF-16 unit, excluding the four ECMAScript line terminators.
fn at(input: &[u16], pattern: &[u8]) -> bool {
    if pattern.is_empty() {
        return true;
    }
    if pattern.starts_with(b".?") {
        return at(input, &pattern[2..])
            || input.first().is_some_and(|unit| {
                ![10, 13, 0x2028, 0x2029].contains(unit) && at(&input[1..], &pattern[2..])
            });
    }
    input.first().is_some_and(|unit| {
        lower(*unit) == u16::from(pattern[0].to_ascii_lowercase()) && at(&input[1..], &pattern[1..])
    })
}
fn any(input: &[u16], patterns: &[&str]) -> bool {
    patterns
        .iter()
        .any(|pattern| (0..input.len()).any(|start| at(&input[start..], pattern.as_bytes())))
}
/// Pure pinned-Pi text matcher for a *current failed* reply, bounded at 64 KiB.
/// Callers must handle context, cancellation and protocol errors separately.
pub fn is_retryable_error(text: &str) -> bool {
    if text.len() > MAX_ERROR_BYTES {
        return false;
    }
    let units: Vec<_> = text.encode_utf16().collect();
    !any(&units, LIMITS) && any(&units, TRANSIENT)
}
/// HTTP fallback applies only to already identified transient status failures.
/// Quota/authentication exclusions take precedence even over that fallback.
pub fn classify_text(text: &str, transient_status: bool) -> ReplyFailureKind {
    if text.len() > MAX_ERROR_BYTES {
        return ReplyFailureKind::Permanent;
    }
    let units: Vec<_> = text.encode_utf16().collect();
    if any(&units, LIMITS) || any(&units, LIMIT_ALIASES) || any(&units, AUTH) {
        ReplyFailureKind::Permanent
    } else if transient_status || any(&units, TRANSIENT) {
        ReplyFailureKind::Transient
    } else {
        ReplyFailureKind::Permanent
    }
}
/// Inspect bounded error code/type/message and OpenRouter's opaque raw detail.
/// Returned classifications retain none of the provider's diagnostic bytes.
pub fn classify_provider_error(value: &Value, transient_status: bool) -> ReplyFailureKind {
    let value = value.get("error").unwrap_or(value);
    if let Some(text) = value.as_str() {
        return classify_text(text, transient_status);
    }
    if !value.is_object() {
        return ReplyFailureKind::Permanent;
    }
    if value.get("code").is_some_and(|code| {
        code.as_u64().is_some_and(|n| [401, 403, 407].contains(&n))
            || code
                .as_str()
                .is_some_and(|s| ["401", "403", "407"].contains(&s))
    }) {
        return ReplyFailureKind::Permanent;
    }
    let mut text = String::new();
    for key in ["code", "type", "message"] {
        match value.get(key) {
            None | Some(Value::Null) => {}
            Some(Value::String(s)) => {
                if text.len().saturating_add(s.len() + 1) > MAX_ERROR_BYTES {
                    return ReplyFailureKind::Permanent;
                }
                text.push_str(s);
                text.push('\n');
            }
            Some(Value::Number(n)) if key == "code" => {
                text.push_str(&n.to_string());
                text.push('\n');
            }
            _ => return ReplyFailureKind::Permanent,
        }
    }
    if let Some(raw) = value
        .get("metadata")
        .and_then(|m| m.get("raw"))
        .and_then(Value::as_str)
    {
        if text.len().saturating_add(raw.len()) > MAX_ERROR_BYTES {
            return ReplyFailureKind::Permanent;
        }
        text.push_str(raw);
    }
    classify_text(&text, transient_status)
}
