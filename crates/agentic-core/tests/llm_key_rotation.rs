use std::time::Instant;

use agentic_core::llm::{KeyPoolConfig, KeyPoolSet, lock_pool};
use agentic_core::settings::Secrets;

const PROVIDER: &str = "fake-provider";
const REF_A: &str = "fake-provider:a";
const REF_B: &str = "fake-provider:b";
const REF_MISSING: &str = "fake-provider:missing";
const SECRET_A: &str = "fake-key-aaaaaaaaaaaa1111";
const SECRET_B: &str = "fake-key-bbbbbbbbbbbb2222";
const MASKED_B: &str = "****2222";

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
