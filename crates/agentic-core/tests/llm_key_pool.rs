use std::time::{Duration, Instant};

use agentic_core::llm::{
    KeyPool, KeyPoolError, KeyState, QUOTA_COOLDOWN, RATE_LIMIT_COOLDOWN, mask_key,
};

const REF_A: &str = "fake-provider:a";
const REF_B: &str = "fake-provider:b";
const SECRET_A: &str = "fake-key-aaaaaaaaaaaa1111";
const SECRET_B: &str = "fake-key-bbbbbbbbbbbb2222";
const SHORT_SECRET: &str = "tiny";
const MASKED_A: &str = "****1111";
const RESET_SECONDS: u64 = 30;
const REQUESTS_LIMIT: &str = "100";
const REQUESTS_REMAINING: &str = "7";
const FAR_FUTURE_FACTOR: u32 = 10;

fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

fn two_keys() -> KeyPool {
    KeyPool::new(pairs(&[(REF_A, SECRET_A), (REF_B, SECRET_B)]))
}

#[test]
fn masks_all_but_last_four() {
    assert_eq!(mask_key(SECRET_A), MASKED_A);
    assert_eq!(mask_key(SHORT_SECRET), "****");
}

#[test]
fn debug_output_never_shows_full_key() {
    let mut pool = two_keys();
    let lease = pool.next_key(Instant::now()).unwrap();
    assert!(!format!("{lease:?}").contains(SECRET_A));
}

#[test]
fn rate_limited_key_is_skipped_until_cooldown_ends() {
    let now = Instant::now();
    let mut pool = two_keys();
    let first = pool.next_key(now).unwrap();
    pool.record_rate_limited(first.index, now, None);
    assert_eq!(pool.next_key(now).unwrap().reference, REF_B);
    let later = now + RATE_LIMIT_COOLDOWN + Duration::from_secs(1);
    assert_eq!(pool.next_key(later).unwrap().reference, REF_B);
    pool.record_rate_limited(1, later, None);
    assert_eq!(pool.next_key(later).unwrap().reference, REF_A);
}

#[test]
fn all_exhausted_reports_clear_error_with_retry_hint() {
    let now = Instant::now();
    let mut pool = two_keys();
    pool.record_exhausted(0, now, None);
    pool.record_exhausted(1, now, Some(Duration::from_secs(RESET_SECONDS)));
    let error = pool.next_key(now).unwrap_err();
    assert_eq!(
        error,
        KeyPoolError::AllUnavailable {
            retry_in: Some(Duration::from_secs(RESET_SECONDS))
        }
    );
    assert!(error.to_string().contains("exhausted"));
    let statuses = pool.status(now);
    assert!(statuses.iter().all(|key| key.state == KeyState::Exhausted));
    assert!(statuses[0].retry_in.unwrap() <= QUOTA_COOLDOWN);
}

#[test]
fn empty_pool_reports_no_keys() {
    let mut pool = KeyPool::new(Vec::new());
    assert_eq!(pool.next_key(Instant::now()), Err(KeyPoolError::NoKeys));
}

#[test]
fn rejected_key_never_returns() {
    let now = Instant::now();
    let mut pool = two_keys();
    pool.record_rejected(0);
    let far = now + QUOTA_COOLDOWN * FAR_FUTURE_FACTOR;
    assert_eq!(pool.next_key(far).unwrap().reference, REF_B);
    assert_eq!(pool.status(far)[0].state, KeyState::Rejected);
}

#[test]
fn status_exposes_quota_from_headers_without_full_key() {
    let now = Instant::now();
    let mut pool = two_keys();
    let headers = pairs(&[
        ("x-ratelimit-limit-requests", REQUESTS_LIMIT),
        ("x-ratelimit-remaining-requests", REQUESTS_REMAINING),
    ]);
    pool.observe_headers(0, &headers);
    let status = &pool.status(now)[0];
    assert_eq!(status.requests_remaining(), Some(7));
    assert_eq!(status.tokens_remaining(), None);
    assert_eq!(status.masked, MASKED_A);
    assert!(!format!("{status:?}").contains(SECRET_A));
}
