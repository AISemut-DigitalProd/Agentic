use super::error_kind::ErrorKind;
use super::marker_match::contains_any;

const HTTP_PAYLOAD_TOO_LARGE: u16 = 413;
const HTTP_PAYMENT_REQUIRED: u16 = 402;

const THINKING_SIGNATURE_MARKERS: [&str; 3] = ["signature", "redacted_thinking", "thinking block"];
const THINKING_WORD: &str = "thinking";
const DAILY_QUOTA_MARKERS: [&str; 7] = [
    "per-day",
    "per day",
    "perday",
    "daily_limit",
    "daily limit",
    "daily quota",
    "requests per day",
];
const BILLING_MARKERS: [&str; 14] = [
    "insufficient_quota",
    "insufficient quota",
    "insufficient credits",
    "insufficient balance",
    "insufficient_balance",
    "credit balance is too low",
    "exceeded your current quota",
    "no resource package",
    "payment required",
    "payment_required",
    "billing_hard_limit",
    "billing hard limit",
    "more credits",
    "out of credits",
];
const CONTENT_POLICY_MARKERS: [&str; 11] = [
    "content_policy",
    "content policy",
    "content_filter",
    "contentfilter",
    "responsibleaipolicyviolation",
    "usage policies",
    "blockreason",
    "prohibited_content",
    "prompt was blocked",
    "sensitive content",
    "safety system",
];
const PAYLOAD_TOO_LARGE_MARKERS: [&str; 7] = [
    "payload too large",
    "payload_too_large",
    "request entity too large",
    "request_too_large",
    "maximum allowed number of bytes",
    "image exceeds",
    "image too large",
];
const MODEL_NOT_FOUND_MARKERS: [&str; 9] = [
    "model_not_found",
    "model not found",
    "unknown model",
    "unsupported model",
    "model_not_supported",
    "not a valid model",
    "no endpoints found",
    "model is not supported",
    "is not found for api version",
];
const MODEL_WORD: &str = "model";
const MODEL_MISSING_PHRASES: [&str; 2] = ["does not exist", "not_found_error"];

pub fn is_daily_quota(message: &str) -> bool {
    contains_any(&message.to_ascii_lowercase(), &DAILY_QUOTA_MARKERS)
}

pub fn is_billing_exhausted(message: &str) -> bool {
    contains_any(&message.to_ascii_lowercase(), &BILLING_MARKERS)
}

pub fn specific_error_kind(http_status: u16, message: &str) -> Option<ErrorKind> {
    let lower = message.to_ascii_lowercase();
    if lower.contains(THINKING_WORD) && contains_any(&lower, &THINKING_SIGNATURE_MARKERS) {
        return Some(ErrorKind::ThinkingSignature);
    }
    if contains_any(&lower, &DAILY_QUOTA_MARKERS) {
        return Some(ErrorKind::DailyQuota);
    }
    if http_status == HTTP_PAYMENT_REQUIRED || contains_any(&lower, &BILLING_MARKERS) {
        return Some(ErrorKind::Billing);
    }
    if contains_any(&lower, &CONTENT_POLICY_MARKERS) {
        return Some(ErrorKind::ContentPolicy);
    }
    if http_status == HTTP_PAYLOAD_TOO_LARGE || contains_any(&lower, &PAYLOAD_TOO_LARGE_MARKERS) {
        return Some(ErrorKind::PayloadTooLarge);
    }
    is_model_missing(&lower).then_some(ErrorKind::ModelNotFound)
}

fn is_model_missing(lower: &str) -> bool {
    contains_any(lower, &MODEL_NOT_FOUND_MARKERS)
        || (lower.contains(MODEL_WORD) && contains_any(lower, &MODEL_MISSING_PHRASES))
}

#[cfg(test)]
mod tests;
