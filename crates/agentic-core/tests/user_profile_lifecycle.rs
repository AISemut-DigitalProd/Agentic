use agentic_core::memory::profile::{
    FAVOURITE_SITE_PREFIX, MIN_VISITS_FOR_FAVOURITE, ProfileLifecycle, SESSIONS_BETWEEN_TIDY,
};
use agentic_core::memory::{MemoryStore, MemoryTarget};
use tempfile::TempDir;

fn lifecycle_with_visits() -> (TempDir, ProfileLifecycle) {
    let dir = TempDir::new().unwrap();
    let history = MemoryStore::at(dir.path().to_path_buf()).visit_history();
    for number in 0..MIN_VISITS_FOR_FAVOURITE {
        let url = format!("https://kopi.example/{number}");
        history.record_at(&url, "Kopi", number as u64).unwrap();
    }
    let lifecycle = ProfileLifecycle::in_dir(dir.path());
    (dir, lifecycle)
}

#[test]
fn ending_a_session_learns_nothing_while_learning_is_off() {
    let (_dir, lifecycle) = lifecycle_with_visits();
    let report = lifecycle.end_session().unwrap();
    assert_eq!(report.learned, 0);
    assert!(lifecycle.profile().entries().is_empty());
    assert_eq!(lifecycle.sessions_since_tidy(), 1);
}

#[test]
fn ending_a_session_learns_favourites_once_learning_is_on() {
    let (_dir, lifecycle) = lifecycle_with_visits();
    lifecycle.consent().set(true).unwrap();
    assert_eq!(lifecycle.end_session().unwrap().learned, 1);
    assert_eq!(lifecycle.end_session().unwrap().learned, 0);
    let entries = lifecycle.profile().entries();
    assert!(entries[0].text.starts_with(FAVOURITE_SITE_PREFIX));
}

#[test]
fn starting_a_session_tidies_after_enough_sessions() {
    let (_dir, lifecycle) = lifecycle_with_visits();
    let store = lifecycle.profile().store();
    store.add(MemoryTarget::User, "Suka kopi").unwrap();
    for _ in 0..SESSIONS_BETWEEN_TIDY {
        lifecycle.end_session().unwrap();
    }
    assert!(lifecycle.tidy_is_due());
    assert!(lifecycle.start_session().unwrap().tidied);
    assert_eq!(lifecycle.sessions_since_tidy(), 0);
    assert!(!lifecycle.start_session().unwrap().tidied);
}

#[test]
fn tidy_now_keeps_entries_and_resets_the_counter() {
    let (_dir, lifecycle) = lifecycle_with_visits();
    let store = lifecycle.profile().store();
    store.add(MemoryTarget::User, "Suka kopi").unwrap();
    store.add(MemoryTarget::User, "Suka teh").unwrap();
    lifecycle.end_session().unwrap();
    lifecycle.tidy_now().unwrap();
    assert_eq!(lifecycle.profile().entries().len(), 2);
    assert_eq!(lifecycle.sessions_since_tidy(), 0);
}

#[test]
fn tidy_now_on_an_empty_profile_does_nothing() {
    let (_dir, lifecycle) = lifecycle_with_visits();
    lifecycle.tidy_now().unwrap();
    assert!(lifecycle.profile().entries().is_empty());
}
