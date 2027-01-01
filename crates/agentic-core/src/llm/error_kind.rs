use std::fmt;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Transient,
    ContextLimit,
    ToolsUnsupported,
    PermanentModel,
    BadRequest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlmError {
    pub message: String,
    pub kind: ErrorKind,
    pub reset_after: Option<Duration>,
}

impl LlmError {
    pub fn new(message: impl Into<String>, kind: ErrorKind) -> Self {
        Self {
            message: message.into(),
            kind,
            reset_after: None,
        }
    }

    pub fn with_reset_after(mut self, reset_after: Option<Duration>) -> Self {
        self.reset_after = reset_after;
        self
    }

    pub fn classified(http_status: u16, message: impl Into<String>) -> Self {
        let message = message.into();
        let kind = classify_error(http_status, &message);
        Self::new(message, kind)
    }
}

impl fmt::Display for LlmError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

const HTTP_BAD_REQUEST: u16 = 400;
const HTTP_PAYLOAD_TOO_LARGE: u16 = 413;
const HTTP_CLIENT_ERRORS: std::ops::Range<u16> = 400..500;
const PERMANENT_STATUSES: [u16; 4] = [401, 403, 404, 410];
const TRANSIENT_STATUSES: [u16; 6] = [408, 429, 500, 502, 503, 504];

const CONTEXT_LIMIT_MARKERS: [&str; 7] = [
    "context length",
    "context_length",
    "maximum context",
    "token limit",
    "too many tokens",
    "prompt is too long",
    "request too large",
];
const TOOLS_UNSUPPORTED_MARKERS: [&str; 6] = [
    "tools",
    "tool_choice",
    "function_call",
    "functions",
    "tool use",
    "not supported",
];
const PERMANENT_MODEL_MARKERS: [&str; 12] = [
    "invalid api key",
    "incorrect api key",
    "unauthorized",
    "model_not_found",
    "does not exist",
    "deprecated",
    "modeldeprecated",
    "model is unavailable",
    "model unavailable",
    "no longer available",
    "retired",
    "sunset",
];
const TRANSIENT_MARKERS: [&str; 14] = [
    "429",
    "502",
    "503",
    "504",
    "rate limit",
    "rate_limit",
    "too many requests",
    "quota",
    "overloaded",
    "temporarily",
    "timeout",
    "timed out",
    "connection reset",
    "curl failed",
];
const CONTEXT_OR_LIMIT_MARKERS: [&str; 13] = [
    "context length",
    "context_length",
    "maximum context",
    "token limit",
    "max_tokens",
    "too many tokens",
    "prompt is too long",
    "request too large",
    "413",
    "429",
    "rate limit",
    "rate_limit",
    "quota",
];

const QUOTA_EXHAUSTED_MARKERS: [&str; 6] = [
    "per-day",
    "per day",
    "daily_limit",
    "daily limit",
    "insufficient_quota",
    "insufficient credits",
];
const RATE_LIMIT_MARKERS: [&str; 4] = ["429", "rate limit", "rate_limit", "too many requests"];

fn contains_any(haystack: &str, markers: &[&str]) -> bool {
    markers
        .iter()
        .any(|marker| contains_marker(haystack, marker))
}

fn contains_marker(haystack: &str, marker: &str) -> bool {
    haystack.match_indices(marker).any(|(start, _)| {
        let before = haystack[..start].chars().next_back();
        let after = haystack[start + marker.len()..].chars().next();
        !before.is_some_and(|c| c.is_ascii_digit()) && !after.is_some_and(|c| c.is_ascii_digit())
    })
}

pub fn classify_error(http_status: u16, message: &str) -> ErrorKind {
    let lower = message.to_ascii_lowercase();
    if http_status == HTTP_PAYLOAD_TOO_LARGE || contains_any(&lower, &CONTEXT_LIMIT_MARKERS) {
        return ErrorKind::ContextLimit;
    }
    if http_status == HTTP_BAD_REQUEST && contains_any(&lower, &TOOLS_UNSUPPORTED_MARKERS) {
        return ErrorKind::ToolsUnsupported;
    }
    if PERMANENT_STATUSES.contains(&http_status) || contains_any(&lower, &PERMANENT_MODEL_MARKERS) {
        return ErrorKind::PermanentModel;
    }
    if TRANSIENT_STATUSES.contains(&http_status) || contains_any(&lower, &TRANSIENT_MARKERS) {
        return ErrorKind::Transient;
    }
    if HTTP_CLIENT_ERRORS.contains(&http_status) {
        return ErrorKind::BadRequest;
    }
    ErrorKind::Transient
}

pub fn is_context_or_limit_error(message: &str) -> bool {
    contains_any(&message.to_ascii_lowercase(), &CONTEXT_OR_LIMIT_MARKERS)
}

pub fn is_quota_exhausted(message: &str) -> bool {
    contains_any(&message.to_ascii_lowercase(), &QUOTA_EXHAUSTED_MARKERS)
}

pub fn is_rate_limit_error(message: &str) -> bool {
    contains_any(&message.to_ascii_lowercase(), &RATE_LIMIT_MARKERS)
}
