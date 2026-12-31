use super::*;

#[test]
fn classifies_each_failure_kind() {
    assert_eq!(
        classify_failure("HTTP 429 rate limit"),
        FailureClass::RateLimit
    );
    assert_eq!(
        classify_failure("HTTP 529 overloaded"),
        FailureClass::Overloaded
    );
    assert_eq!(
        classify_failure("insufficient_quota"),
        FailureClass::Billing
    );
    assert_eq!(
        classify_failure("OpenRouter Free: Rate limit exceeded: free-models-per-day"),
        FailureClass::Quota
    );
    assert_eq!(
        classify_failure("HTTP 401 unauthorized"),
        FailureClass::Auth
    );
    assert_eq!(
        classify_failure("prompt is too long"),
        FailureClass::ContextOverflow
    );
    assert_eq!(classify_failure("connection reset"), FailureClass::Other);
}

#[test]
fn classifies_the_new_failure_kinds() {
    let cases = [
        ("content_policy_violation", FailureClass::ContentPolicy),
        ("Request entity too large", FailureClass::PayloadTooLarge),
        ("model_not_found", FailureClass::ModelNotFound),
        (
            "Invalid `signature` in `thinking` block",
            FailureClass::ThinkingSignature,
        ),
        ("credit balance is too low", FailureClass::Billing),
    ];
    for (message, expected) in cases {
        assert_eq!(classify_failure(message), expected, "{message}");
    }
}

#[test]
fn a_mixed_failure_prefers_the_retryable_model() {
    let error =
        "All models failed — A: Rate limit exceeded: free-models-per-day | B: HTTP 529 overloaded";
    assert_eq!(classify_failure(error), FailureClass::Overloaded);
    let labels = failing_labels(error, FailureClass::skips_the_failed_model);
    assert_eq!(labels, vec!["A".to_string()]);
}

#[test]
fn retry_after_reads_headers_and_prose() {
    assert_eq!(
        retry_after("429 Retry-After: 12"),
        Some(Duration::from_secs(12))
    );
    assert_eq!(
        retry_after("please try again in 7s."),
        Some(Duration::from_secs(7))
    );
    assert_eq!(retry_after("retry after 99999"), Some(MAX_RETRY_AFTER));
    assert_eq!(MAX_RETRY_AFTER, Duration::from_secs(900));
    assert_eq!(retry_after("429 rate limit"), None);
}
