use std::time::{Duration, Instant};

use agentic_core::llm::{
    CircuitBreaker, ErrorKind, LlmError, MAX_RESET_COOLDOWN, TRANSIENT_COOLDOWN,
    is_entitlement_rejection, parse_header_seconds, parse_rate_limit_state,
    reset_after_from_headers,
};

const MODEL_KEY: &str = "provider/model";
const OTHER_KEY: &str = "provider/other";

fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

#[test]
fn parses_plain_and_compound_durations() {
    assert_eq!(parse_header_seconds("30"), Some(30.0));
    assert_eq!(parse_header_seconds("1m30s"), Some(90.0));
    assert_eq!(parse_header_seconds("250ms"), Some(0.25));
    assert_eq!(parse_header_seconds("1h"), Some(3600.0));
    assert_eq!(parse_header_seconds("soon"), None);
    assert_eq!(parse_header_seconds("-5"), None);
}

#[test]
fn parses_rate_limit_buckets_case_insensitively() {
    let headers = pairs(&[
        ("X-RateLimit-Limit-Requests", "100"),
        ("X-RateLimit-Remaining-Requests", "40"),
        ("X-RateLimit-Reset-Requests", "12.5"),
        ("x-ratelimit-limit-tokens-1h", "1000"),
        ("x-ratelimit-remaining-tokens-1h", "0"),
    ]);
    let state = parse_rate_limit_state(&headers).unwrap();
    assert_eq!(state.requests_minute.used(), 60);
    assert_eq!(state.requests_minute.reset_seconds, 12.5);
    assert!(state.tokens_hour.is_exhausted());
    assert!(parse_rate_limit_state(&pairs(&[("content-type", "json")])).is_none());
}

#[test]
fn reset_prefers_retry_after_then_exhausted_bucket() {
    let retry = pairs(&[("Retry-After", "7")]);
    assert_eq!(
        reset_after_from_headers(&retry),
        Some(Duration::from_secs(7))
    );
    let exhausted = pairs(&[
        ("x-ratelimit-limit-requests", "10"),
        ("x-ratelimit-remaining-requests", "0"),
        ("x-ratelimit-reset-requests", "45"),
        ("x-ratelimit-limit-tokens", "10"),
        ("x-ratelimit-remaining-tokens", "0"),
        ("x-ratelimit-reset-tokens", "20"),
    ]);
    assert_eq!(
        reset_after_from_headers(&exhausted),
        Some(Duration::from_secs(20))
    );
    let healthy = pairs(&[
        ("x-ratelimit-limit-requests", "10"),
        ("x-ratelimit-remaining-requests", "5"),
        ("x-ratelimit-reset-requests", "45"),
    ]);
    assert_eq!(reset_after_from_headers(&healthy), None);
}

#[test]
fn breaker_opens_for_header_reset_instead_of_fixed_cooldown() {
    let now = Instant::now();
    let mut breaker = CircuitBreaker::new();
    let reset = Duration::from_secs(30);
    breaker.record_failure_with_reset(MODEL_KEY, ErrorKind::Transient, now, Some(reset));
    assert!(breaker.is_open(MODEL_KEY, now + Duration::from_secs(29)));
    assert!(!breaker.is_open(MODEL_KEY, now + Duration::from_secs(31)));
    assert!(reset < TRANSIENT_COOLDOWN);
}

#[test]
fn breaker_caps_huge_reset_and_keeps_threshold_without_reset() {
    let now = Instant::now();
    let mut breaker = CircuitBreaker::new();
    let huge = Duration::from_secs(10 * 24 * 3600);
    breaker.record_failure_with_reset(MODEL_KEY, ErrorKind::Transient, now, Some(huge));
    assert!(!breaker.is_open(MODEL_KEY, now + MAX_RESET_COOLDOWN + Duration::from_secs(1)));
    breaker.record_failure(OTHER_KEY, ErrorKind::Transient, now);
    assert!(!breaker.is_open(OTHER_KEY, now));
}

#[test]
fn rejected_models_stay_closed_off_for_the_session() {
    let now = Instant::now();
    let mut breaker = CircuitBreaker::new();
    breaker.mark_rejected(MODEL_KEY);
    assert!(breaker.is_rejected(MODEL_KEY));
    assert!(breaker.is_open(MODEL_KEY, now + Duration::from_secs(100_000)));
    assert!(!breaker.is_open(OTHER_KEY, now));
}

#[test]
fn detects_entitlement_rejections() {
    assert!(is_entitlement_rejection(
        "Your account is not entitled to this model"
    ));
    assert!(is_entitlement_rejection("Permission denied for model"));
    assert!(!is_entitlement_rejection("rate limit exceeded"));
}

#[test]
fn llm_error_carries_reset_after() {
    let error = LlmError::new("slow down", ErrorKind::Transient)
        .with_reset_after(Some(Duration::from_secs(3)));
    assert_eq!(error.reset_after, Some(Duration::from_secs(3)));
    assert_eq!(LlmError::classified(429, "x").reset_after, None);
}
