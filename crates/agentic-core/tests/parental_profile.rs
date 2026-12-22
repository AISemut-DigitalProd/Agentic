use std::path::Path;

use agentic_core::parental::{
    PARENTAL_DIR, ParentalError, PolicyStore, ProfileKind, ProfileStore, SESSION_TTL_SECS,
};
use agentic_core::settings::AppPaths;

const PIN: &str = "4827";
const WRONG_PIN: &str = "0000";
const NOW: u64 = 1_000;
const LOCKOUT_ATTEMPTS: usize = 10;

fn open(root: &Path) -> (ProfileStore, AppPaths) {
    let paths = AppPaths::at(root);
    (ProfileStore::open(&paths), paths)
}

fn read_all_text(dir: &Path) -> String {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file())
        .map(|path| std::fs::read_to_string(path).unwrap_or_default())
        .collect()
}

#[test]
fn pin_is_stored_hashed_never_in_plain_text() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, paths) = open(root.path());
    profiles.set_initial_pin(PIN).unwrap();
    assert!(profiles.has_pin());
    let stored = read_all_text(&paths.data_dir.join(PARENTAL_DIR));
    assert!(!stored.is_empty());
    assert!(!stored.contains(PIN));
}

#[test]
fn weak_pin_and_second_initial_pin_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, _) = open(root.path());
    assert_eq!(profiles.set_initial_pin("12"), Err(ParentalError::WeakPin));
    profiles.set_initial_pin(PIN).unwrap();
    assert_eq!(
        profiles.set_initial_pin("9999"),
        Err(ParentalError::PinAlreadySet)
    );
}

#[test]
fn wrong_pin_fails_then_locks_out() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, _) = open(root.path());
    profiles.set_initial_pin(PIN).unwrap();
    profiles.switch_to_child().unwrap();
    assert_eq!(
        profiles.switch_to_parent(WRONG_PIN, NOW).err(),
        Some(ParentalError::WrongPin)
    );
    let mut last = None;
    for _ in 0..LOCKOUT_ATTEMPTS {
        last = profiles.switch_to_parent(WRONG_PIN, NOW).err();
    }
    assert!(matches!(last, Some(ParentalError::LockedOut { .. })));
    assert!(matches!(
        profiles.switch_to_parent(PIN, NOW).err(),
        Some(ParentalError::LockedOut { .. })
    ));
    assert_eq!(profiles.active(), ProfileKind::Child);
}

#[test]
fn correct_pin_switches_to_parent() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, _) = open(root.path());
    profiles.set_initial_pin(PIN).unwrap();
    profiles.switch_to_child().unwrap();
    assert_eq!(profiles.active(), ProfileKind::Child);
    let session = profiles.switch_to_parent(PIN, NOW).unwrap();
    assert_eq!(profiles.active(), ProfileKind::Parent);
    assert!(session.is_valid_at(NOW));
}

#[test]
fn profiles_have_separate_namespaces() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, _) = open(root.path());
    let parent = profiles.namespace_paths(ProfileKind::Parent);
    let child = profiles.namespace_paths(ProfileKind::Child);
    assert_ne!(parent.data_dir, child.data_dir);
    assert_ne!(parent.config_dir, child.config_dir);
    assert_ne!(parent.settings_file(), child.settings_file());
}

#[test]
fn expired_session_cannot_change_policy() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, paths) = open(root.path());
    profiles.set_initial_pin(PIN).unwrap();
    let session = profiles.verify_for_session(PIN, NOW).unwrap();
    let policies = PolicyStore::in_dir(&paths.data_dir.join(PARENTAL_DIR));
    let later = NOW + SESSION_TTL_SECS + 1;
    let result = policies.update(&session, later, |policy| policy.study_mode = true);
    assert_eq!(result.err(), Some(ParentalError::SessionRequired));
    assert!(!policies.load().study_mode);
    policies
        .update(&session, NOW, |policy| policy.study_mode = true)
        .unwrap();
    assert!(policies.load().study_mode);
}
