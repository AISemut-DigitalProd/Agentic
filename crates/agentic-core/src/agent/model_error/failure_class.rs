use std::time::Duration;

use crate::llm::{
    ErrorKind, is_context_or_limit_error, is_rate_limit_error, parse_header_duration,
    specific_error_kind,
};

const OVERLOADED_MARKERS: [&str; 6] = [
    "overloaded",
    "503",
    "529",
    "service unavailable",
    "capacity",
    "temporarily",
];
const AUTH_MARKERS: [&str; 7] = [
    "401",
    "403",
    "404",
    "invalid",
    "unauthorized",
    "forbidden",
    "authentication",
];
pub const FAILURE_SEPARATOR: &str = " | ";
const ALL_FAILED_PREFIX: &str = "All models failed — ";
const LABEL_SEPARATOR: &str = ": ";
const RETRY_AFTER_MARKERS: [&str; 5] = [
    "retry-after",
    "retry after",
    "try again in",
    "retry in",
    "retry_after",
];
const RETRY_AFTER_SKIPPED: [char; 4] = [':', '=', ' ', '"'];
const MAX_RETRY_AFTER: Duration = Duration::from_secs(15 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureClass {
    RateLimit,
    Overloaded,
    Quota,
    Billing,
    ContentPolicy,
    PayloadTooLarge,
    ModelNotFound,
    ThinkingSignature,
    Auth,
    ContextOverflow,
    Other,
}

impl FailureClass {
    pub fn skips_the_failed_model(self) -> bool {
        matches!(
            self,
            Self::Auth | Self::ModelNotFound | Self::Quota | Self::Billing
        )
    }

    fn priority(self) -> u8 {
        match self {
            Self::ContextOverflow | Self::PayloadTooLarge | Self::ThinkingSignature => 0,
            Self::RateLimit | Self::Overloaded | Self::Other => 1,
            Self::Auth | Self::ModelNotFound => 2,
            Self::Quota | Self::Billing | Self::ContentPolicy => 3,
        }
    }
}

pub fn classify_failure(error: &str) -> FailureClass {
    failure_segments(error)
        .map(classify_segment)
        .min_by_key(|class| class.priority())
        .unwrap_or(FailureClass::Other)
}

pub fn failing_labels(error: &str, wanted: fn(FailureClass) -> bool) -> Vec<String> {
    failure_segments(error)
        .filter(|segment| wanted(classify_segment(segment)))
        .filter_map(|segment| segment.split_once(LABEL_SEPARATOR))
        .map(|(label, _)| label.trim().to_string())
        .filter(|label| !label.is_empty())
        .collect()
}

pub fn failure_segments(error: &str) -> impl Iterator<Item = &str> {
    error
        .strip_prefix(ALL_FAILED_PREFIX)
        .unwrap_or(error)
        .split(FAILURE_SEPARATOR)
}

fn classify_segment(segment: &str) -> FailureClass {
    if let Some(kind) = specific_error_kind(0, segment) {
        return class_of_kind(kind);
    }
    let lower = segment.to_ascii_lowercase();
    if is_rate_limit_error(segment) {
        return FailureClass::RateLimit;
    }
    if contains_any(&lower, &OVERLOADED_MARKERS) {
        return FailureClass::Overloaded;
    }
    if is_context_or_limit_error(segment) {
        return FailureClass::ContextOverflow;
    }
    if contains_any(&lower, &AUTH_MARKERS) {
        return FailureClass::Auth;
    }
    FailureClass::Other
}

fn class_of_kind(kind: ErrorKind) -> FailureClass {
    match kind {
        ErrorKind::DailyQuota => FailureClass::Quota,
        ErrorKind::Billing => FailureClass::Billing,
        ErrorKind::ContentPolicy => FailureClass::ContentPolicy,
        ErrorKind::PayloadTooLarge => FailureClass::PayloadTooLarge,
        ErrorKind::ModelNotFound => FailureClass::ModelNotFound,
        ErrorKind::ThinkingSignature => FailureClass::ThinkingSignature,
        _ => FailureClass::Other,
    }
}

pub fn retry_after(error: &str) -> Option<Duration> {
    let lower = error.to_ascii_lowercase();
    RETRY_AFTER_MARKERS
        .iter()
        .find_map(|marker| lower.find(marker).map(|at| &lower[at + marker.len()..]))
        .and_then(duration_after_marker)
        .map(|wait| wait.min(MAX_RETRY_AFTER))
}

fn duration_after_marker(rest: &str) -> Option<Duration> {
    let value = rest.trim_start_matches(RETRY_AFTER_SKIPPED);
    let number_end = value
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(value.len());
    if number_end == 0 {
        return None;
    }
    let unit_end = value[number_end..]
        .find(|c: char| !c.is_ascii_alphabetic())
        .map_or(value.len(), |offset| number_end + offset);
    parse_header_duration(&value[..unit_end])
        .or_else(|| parse_header_duration(&value[..number_end]))
}

fn contains_any(haystack: &str, markers: &[&str]) -> bool {
    markers.iter().any(|marker| haystack.contains(marker))
}

#[cfg(test)]
mod tests;
