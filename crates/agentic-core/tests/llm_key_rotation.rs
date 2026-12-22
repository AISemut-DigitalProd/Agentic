use std::sync::{Arc, Mutex};
use std::time::Instant;

use agentic_core::llm::{
    ErrorKind, KeyPool, KeyPoolConfig, KeyPoolSet, KeyState, LlmError, lock_pool, with_rotation,
};
use agentic_core::settings::Secrets;

const PROVIDER: &str = "fake-provider";
const REF_A: &str = "fake-provider:a";
const REF_B: &str = "fake-provider:b";
const REF_MISSING: &str = "fake-provider:missing";
const SECRET_A: &str = "fake-key-aaaaaaaaaaaa1111";
const SECRET_B: &str = "fake-key-bbbbbbbbbbbb2222";
const MASKED_B: &str = "****2222";

fn two_keys() -> KeyPool {
    KeyPool::new(vec![
        (REF_A.to_string(), SECRET_A.to_string()),
        (REF_B.to_string(), SECRET_B.to_string()),
    ])
}

fn shared(pool: KeyPool) -> Arc<Mutex<KeyPool>> {
    Arc::new(Mutex::new(pool))
}

fn rate_limited() -> LlmError {
    LlmError::new("HTTP 429 Too Many Requests", ErrorKind::Transient)
}

#[tokio::test]
async fn rotation_switches_to_next_key_on_429() {
    let pool = shared(two_keys());
    let used = Arc::new(Mutex::new(Vec::new()));
    let log = used.clone();
    let result = with_rotation(&pool, move |lease| {
        let log = log.clone();
        async move {
            log.lock().unwrap().push(lease.reference.clone());
            if lease.reference == REF_A {
                return Err(rate_limited());
            }
            Ok(lease.secret.len())
        }
    })
    .await;
    assert_eq!(result.unwrap(), SECRET_B.len());
    assert_eq!(*used.lock().unwrap(), vec![REF_A, REF_B]);
    let states = lock_pool(&pool).status(Instant::now());
    assert_eq!(states[0].state, KeyState::CoolingDown);
}

#[tokio::test]
async fn rotation_marks_quota_errors_exhausted_then_fails_clearly() {
    let pool = shared(two_keys());
    let result: Result<(), LlmError> = with_rotation(&pool, |_| async {
        Err(LlmError::new(
            "You exceeded your current quota",
            ErrorKind::Transient,
        ))
    })
    .await;
    let error = result.unwrap_err();
    assert!(error.message.contains("exhausted"));
    assert!(error.reset_after.is_some());
    let statuses = lock_pool(&pool).status(Instant::now());
    assert!(statuses.iter().all(|key| key.state == KeyState::Exhausted));
}

#[tokio::test]
async fn rotation_returns_other_errors_without_switching() {
    let pool = shared(two_keys());
    let calls = Arc::new(Mutex::new(0));
    let counter = calls.clone();
    let result: Result<(), LlmError> = with_rotation(&pool, move |_| {
        let counter = counter.clone();
        async move {
            *counter.lock().unwrap() += 1;
            Err(LlmError::new("bad payload", ErrorKind::BadRequest))
        }
    })
    .await;
    assert_eq!(result.unwrap_err().message, "bad payload");
    assert_eq!(*calls.lock().unwrap(), 1);
}

#[tokio::test]
async fn rotation_skips_rejected_key() {
    let pool = shared(two_keys());
    let result = with_rotation(&pool, |lease| async move {
        if lease.reference == REF_A {
            return Err(LlmError::new("Invalid API key", ErrorKind::PermanentModel));
        }
        Ok(lease.reference)
    })
    .await;
    assert_eq!(result.unwrap(), REF_B);
    let states = lock_pool(&pool).status(Instant::now());
    assert_eq!(states[0].state, KeyState::Rejected);
}

#[test]
fn pool_set_resolves_references_and_reports_missing() {
    let references = vec![
        REF_A.to_string(),
        REF_MISSING.to_string(),
        REF_B.to_string(),
    ];
    let config = KeyPoolConfig([(PROVIDER.to_string(), references)].into());
    let mut secrets = Secrets::default();
    secrets.set(REF_A.to_string(), SECRET_A.to_string());
    secrets.set(REF_B.to_string(), SECRET_B.to_string());
    let set = KeyPoolSet::from_secrets(&config, &secrets);
    assert_eq!(set.missing_references(), [REF_MISSING.to_string()]);
    assert_eq!(
        set.pool(PROVIDER).map(|pool| lock_pool(&pool).len()),
        Some(2)
    );
    let view = set.quota_view(Instant::now());
    assert_eq!(view[PROVIDER][1].masked, MASKED_B);
    assert!(set.pool("other").is_none());
}
