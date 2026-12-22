use agentic_core::memory::profile::{
    FAVOURITE_SITE_PREFIX, MIN_VISITS_FOR_FAVOURITE, PREFERRED_FORMAT_PREFIX, ProfileConsent,
    UserProfile, learn_from_visits,
};
use agentic_core::memory::{MemoryStore, MemoryTarget};
use tempfile::TempDir;

const FAVOURITE_HOST: &str = "kopi.example";
const RARE_HOST: &str = "rare.example";

fn setup() -> (TempDir, MemoryStore, ProfileConsent) {
    let dir = TempDir::new().unwrap();
    let store = MemoryStore::at(dir.path().to_path_buf());
    let consent = ProfileConsent::in_dir(dir.path());
    let history = store.visit_history();
    for number in 0..MIN_VISITS_FOR_FAVOURITE {
        let url = format!("https://www.{FAVOURITE_HOST}/laporan-{number}.pdf");
        history.record_at(&url, "Laporan", number as u64).unwrap();
    }
    history
        .record_at(&format!("https://{RARE_HOST}/"), "Jarang", 99)
        .unwrap();
    (dir, store, consent)
}

#[test]
fn consent_is_off_by_default_and_learns_nothing() {
    let (_dir, store, consent) = setup();
    assert!(!consent.is_granted());
    let added = learn_from_visits(&consent, &store.visit_history(), &store).unwrap();
    assert_eq!(added, 0);
    assert!(store.list(MemoryTarget::User).is_empty());
}

#[test]
fn consent_on_learns_favourite_sites_and_formats() {
    let (_dir, store, consent) = setup();
    consent.set(true).unwrap();
    assert!(consent.is_granted());
    let added = learn_from_visits(&consent, &store.visit_history(), &store).unwrap();
    assert_eq!(added, 2);
    let entries = store.list(MemoryTarget::User);
    assert!(entries.contains(&format!("{FAVOURITE_SITE_PREFIX}{FAVOURITE_HOST}")));
    assert!(entries.contains(&format!("{PREFERRED_FORMAT_PREFIX}pdf")));
    assert!(!entries.iter().any(|entry| entry.contains(RARE_HOST)));
}

#[test]
fn learning_twice_does_not_duplicate_entries() {
    let (_dir, store, consent) = setup();
    consent.set(true).unwrap();
    learn_from_visits(&consent, &store.visit_history(), &store).unwrap();
    let second = learn_from_visits(&consent, &store.visit_history(), &store).unwrap();
    assert_eq!(second, 0);
}

#[test]
fn withdrawing_consent_stops_learning() {
    let (_dir, store, consent) = setup();
    consent.set(true).unwrap();
    consent.set(false).unwrap();
    let added = learn_from_visits(&consent, &store.visit_history(), &store).unwrap();
    assert_eq!(added, 0);
}

#[test]
fn entries_can_be_listed_and_deleted() {
    let (_dir, store, consent) = setup();
    consent.set(true).unwrap();
    learn_from_visits(&consent, &store.visit_history(), &store).unwrap();
    let profile = UserProfile::new(store);
    let entries = profile.entries();
    assert_eq!(entries.len(), 2);
    let removed = profile.delete(0).unwrap();
    assert_eq!(removed, entries[0].text);
    assert_eq!(profile.entries().len(), 1);
    assert!(profile.delete(5).is_err());
    profile.delete_all().unwrap();
    assert!(profile.entries().is_empty());
}
