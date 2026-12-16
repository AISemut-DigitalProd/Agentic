use agentic_core::guard::{
    FailureKind, RetryBudget, RetryDecision, StagnationGuard, StagnationVerdict, classify_failure,
};

#[test]
fn stagnation_switches_then_pauses_on_unchanged_dom() {
    let mut guard = StagnationGuard::default();
    assert_eq!(guard.observe("click:e5", "fp1"), StagnationVerdict::Ok);
    assert_eq!(
        guard.observe("click:e5", "fp1"),
        StagnationVerdict::SwitchStrategy
    );
    assert_eq!(
        guard.observe("click:e5", "fp1"),
        StagnationVerdict::PauseForUser
    );
    assert_eq!(guard.observe("click:e5", "fp2"), StagnationVerdict::Ok);
    assert_eq!(guard.observe("type:e6", "fp2"), StagnationVerdict::Ok);
}

#[test]
fn empty_fingerprint_counts_as_unchanged() {
    let mut guard = StagnationGuard::default();
    guard.observe("click:e1", "");
    assert_eq!(
        guard.observe("click:e1", ""),
        StagnationVerdict::SwitchStrategy
    );
}

#[test]
fn failures_are_classified_like_mochi() {
    let cases = [
        ("Connection timeout after 30s", FailureKind::Timeout),
        ("503 service unavailable", FailureKind::NetworkTransient),
        ("element not found", FailureKind::SelectorNotFound),
        (
            "selector .btn-primary did not match",
            FailureKind::SelectorNotFound,
        ),
        ("401 unauthorized", FailureKind::AuthRequired),
        ("sign-in required", FailureKind::AuthRequired),
        ("captcha challenge", FailureKind::Blocked),
        ("access denied", FailureKind::Blocked),
        ("weird runtime failure", FailureKind::ToolError),
    ];
    for (detail, kind) in cases {
        assert_eq!(classify_failure(detail), kind, "{detail}");
    }
}

#[test]
fn retry_budget_backs_off_then_stops_per_action() {
    let mut budget = RetryBudget::default();
    let first = budget.record_attempt("browser.click", "element not found");
    let RetryDecision::Retry {
        attempt,
        remaining_run,
        backoff_ms,
        hint,
        ..
    } = first
    else {
        panic!("expected retry");
    };
    assert_eq!((attempt, remaining_run, backoff_ms), (1, 5, 400));
    assert!(hint.contains("Re-observe"));
    let second = budget.record_attempt("browser.click", "element not found");
    assert!(matches!(
        second,
        RetryDecision::Retry {
            attempt: 2,
            backoff_ms: 800,
            ..
        }
    ));
    let third = budget.record_attempt("browser.click", "element not found");
    let RetryDecision::Stop { human_summary, .. } = third else {
        panic!("expected stop");
    };
    assert!(human_summary.contains("Retry budget exhausted after 2 retries this run."));
    assert!(budget.last_summary().is_some());
}

#[test]
fn retry_budget_caps_the_whole_run_at_six() {
    let mut budget = RetryBudget::default();
    for index in 0..6 {
        let key = format!("browser.click.{index}");
        assert!(matches!(
            budget.record_attempt(&key, "timeout"),
            RetryDecision::Retry { .. }
        ));
    }
    assert!(matches!(
        budget.record_attempt("browser.type", "timeout"),
        RetryDecision::Stop {
            kind: FailureKind::Timeout,
            ..
        }
    ));
}

#[test]
fn auth_and_blocked_failures_never_retry() {
    let mut budget = RetryBudget::default();
    let decision = budget.record_attempt("browser.type", "401 login");
    let RetryDecision::Stop {
        kind,
        human_summary,
    } = decision
    else {
        panic!("expected stop");
    };
    assert_eq!(kind, FailureKind::AuthRequired);
    assert!(human_summary.starts_with("browser.type: sign-in required"));
}
