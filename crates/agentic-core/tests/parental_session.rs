#[path = "support/fake_clock.rs"]
mod fake_clock;

use std::sync::Arc;

use agentic_core::parental::{ParentalError, ParentalService, SECS_PER_DAY, SESSION_TTL_SECS};
use agentic_core::settings::AppPaths;
use fake_clock::FakeClock;
use serde_json::json;
use tempfile::TempDir;

const PIN: &str = "4827";
const WRONG_PIN: &str = "0000";
const NOW: u64 = 5 * SECS_PER_DAY + 10 * 3600;
const LOCKOUT_ATTEMPTS: usize = 5;
const SAVED_DAILY_MINUTES: u32 = 30;
const ALL_CATEGORY_COUNT: usize = 7;

fn service(root: &TempDir) -> (ParentalService, FakeClock) {
    let clock = FakeClock::at(NOW, 0);
    let service = ParentalService::open(&AppPaths::at(root.path()), Arc::new(clock.clone()));
    (service, clock)
}

#[test]
fn nothing_is_enforced_before_setup() {
    let root = TempDir::new().unwrap();
    let (service, _) = service(&root);
    assert!(!service.configured());
    assert!(!service.child_active());
    assert!(service.check_prompt("matikan filter orang tua").is_ok());
    assert_eq!(service.lock().err(), Some(ParentalError::NoPinSet));
}

#[test]
fn setup_opens_a_session_and_lock_activates_the_child_profile() {
    let root = TempDir::new().unwrap();
    let (service, _) = service(&root);
    service.setup(PIN).unwrap();
    assert!(service.configured());
    assert!(!service.child_active());
    assert_eq!(service.setup(PIN).err(), Some(ParentalError::PinAlreadySet));
    service.lock().unwrap();
    assert!(service.child_active());
    assert_eq!(service.summary_json()["locked"], json!(true));
    service.unlock(PIN).unwrap();
    assert!(!service.child_active());
    assert_eq!(service.summary_json()["locked"], json!(false));
}

#[test]
fn weak_pin_is_rejected_without_creating_a_pin() {
    let root = TempDir::new().unwrap();
    let (service, _) = service(&root);
    assert_eq!(service.setup("12").err(), Some(ParentalError::WeakPin));
    assert!(!service.configured());
}

#[test]
fn wrong_pins_lock_the_parent_out_temporarily() {
    let root = TempDir::new().unwrap();
    let (service, _) = service(&root);
    service.setup(PIN).unwrap();
    service.lock().unwrap();
    assert_eq!(
        service.unlock(WRONG_PIN).err(),
        Some(ParentalError::WrongPin)
    );
    for _ in 1..LOCKOUT_ATTEMPTS {
        service.unlock(WRONG_PIN).ok();
    }
    assert!(matches!(
        service.unlock(PIN).err(),
        Some(ParentalError::LockedOut { .. })
    ));
    assert!(service.child_active());
}

#[test]
fn policy_and_decisions_need_an_unlocked_session() {
    let root = TempDir::new().unwrap();
    let (service, _) = service(&root);
    service.setup(PIN).unwrap();
    service.lock().unwrap();
    let patch = json!({"study_mode": true});
    let needs_session = Some(ParentalError::SessionRequired);
    assert_eq!(service.save_policy(&patch).err(), needs_session);
    assert_eq!(service.decide(1, true).err(), needs_session);
    assert_eq!(service.queue().err(), needs_session);
    assert_eq!(service.report(None).err(), needs_session);
    service.unlock(PIN).unwrap();
    let saved = service.save_policy(&patch).unwrap();
    assert!(saved.study_mode);
    assert!(service.policy().study_mode);
}

#[test]
fn policy_patch_merges_nested_fields_and_rejects_bad_shapes() {
    let root = TempDir::new().unwrap();
    let (service, _) = service(&root);
    service.setup(PIN).unwrap();
    let patch = json!({
        "child_name": "Bima",
        "filter": {"strict_allow_only": true},
        "limits": {"daily_minutes": SAVED_DAILY_MINUTES}
    });
    let saved = service.save_policy(&patch).unwrap();
    assert_eq!(saved.child_name, "Bima");
    assert!(saved.filter.strict_allow_only);
    assert_eq!(saved.filter.blocked_categories.len(), ALL_CATEGORY_COUNT);
    assert_eq!(saved.limits.daily_minutes, Some(SAVED_DAILY_MINUTES));
    let bad = json!({"child_age": "tua"});
    assert!(matches!(
        service.save_policy(&bad).err(),
        Some(ParentalError::Storage(_))
    ));
    assert_eq!(service.policy().child_name, "Bima");
}

#[test]
fn expired_session_relocks_into_the_child_profile() {
    let root = TempDir::new().unwrap();
    let (service, clock) = service(&root);
    service.setup(PIN).unwrap();
    assert!(!service.child_active());
    clock.set(NOW + SESSION_TTL_SECS + 1);
    assert!(service.child_active());
    assert_eq!(
        service.save_policy(&json!({"study_mode": true})).err(),
        Some(ParentalError::SessionRequired)
    );
}

#[test]
fn status_shows_policy_only_while_unlocked() {
    let root = TempDir::new().unwrap();
    let (service, _) = service(&root);
    service.setup(PIN).unwrap();
    assert!(service.status_json().get("policy").is_some());
    service.lock().unwrap();
    let status = service.status_json();
    assert!(status.get("policy").is_none());
    assert_eq!(status["active"], json!(true));
    assert_eq!(status["childName"], json!("Anak"));
}
