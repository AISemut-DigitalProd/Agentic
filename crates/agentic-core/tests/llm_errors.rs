use std::time::{Duration, Instant};

use agentic_core::llm::{CircuitBreaker, ErrorKind, classify_error, is_context_or_limit_error};

#[test]
fn classifies_known_errors() {
    assert_eq!(classify_error(413, ""), ErrorKind::ContextLimit);
    assert_eq!(
        classify_error(400, "maximum context length exceeded"),
        ErrorKind::ContextLimit
    );
    assert_eq!(
        classify_error(400, "tool_choice is not supported"),
        ErrorKind::ToolsUnsupported
    );
    assert_eq!(
        classify_error(401, "Invalid API Key"),
        ErrorKind::PermanentModel
    );
    assert_eq!(
        classify_error(0, "model_not_found"),
        ErrorKind::PermanentModel
    );
    assert_eq!(
        classify_error(
            410,
            r#"{"type":"error","error":{"type":"ModelDeprecated","message":"Model seaglass-alpha-free has been deprecated."}}"#
        ),
        ErrorKind::PermanentModel
    );
    assert_eq!(
        classify_error(
            400,
            r#"{"error":{"type":"server_error","message":"Upstream request failed: Model is unavailable."}}"#
        ),
        ErrorKind::PermanentModel
    );
    assert_eq!(classify_error(503, ""), ErrorKind::Transient);
    assert_eq!(
        classify_error(0, "connection reset by peer"),
        ErrorKind::Transient
    );
    assert_eq!(classify_error(422, "bad field"), ErrorKind::BadRequest);
    assert_eq!(classify_error(0, "weird"), ErrorKind::Transient);
}

#[test]
fn context_or_limit_matches_rate_limits_too() {
    assert!(is_context_or_limit_error("HTTP 429 rate limit"));
    assert!(is_context_or_limit_error("max_tokens exceeded"));
    assert!(!is_context_or_limit_error("invalid api key"));
}

#[test]
fn permanent_failure_opens_for_300_seconds() {
    let mut breaker = CircuitBreaker::new();
    let now = Instant::now();
    breaker.record_failure("k", ErrorKind::PermanentModel, now);
    assert!(breaker.is_open("k", now + Duration::from_secs(299)));
    assert!(!breaker.is_open("k", now + Duration::from_secs(300)));
}

#[test]
fn third_transient_failure_opens_for_120_seconds() {
    let mut breaker = CircuitBreaker::new();
    let now = Instant::now();
    breaker.record_failure("k", ErrorKind::Transient, now);
    breaker.record_failure("k", ErrorKind::Transient, now);
    assert!(!breaker.is_open("k", now));
    breaker.record_failure("k", ErrorKind::Transient, now);
    assert!(breaker.is_open("k", now + Duration::from_secs(119)));
    assert!(!breaker.is_open("k", now + Duration::from_secs(120)));
    breaker.record_success("k");
    assert!(!breaker.is_open("k", now));
}

#[test]
fn tools_support_is_tracked_per_key() {
    let mut breaker = CircuitBreaker::new();
    assert!(breaker.supports_tools("k"));
    breaker.mark_tools_unsupported("k");
    assert!(!breaker.supports_tools("k"));
    assert!(breaker.supports_tools("other"));
}
