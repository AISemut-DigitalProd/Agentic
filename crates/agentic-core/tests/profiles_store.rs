use std::path::Path;

use agentic_core::parental::{ParentalError, ProfileKind, ProfileStore as ParentalStore};
use agentic_core::profiles::{
    AgentProfile, AgentProfileKind, AgentProfileStore, ProfileError, validate_id,
};
use agentic_core::settings::{AgentSettings, AppPaths, save_settings};

const PIN: &str = "4827";
const NOW: u64 = 1_000;
const AFTER_EXPIRY: u64 = 1_000_000;

fn store(root: &Path) -> (AgentProfileStore, AppPaths) {
    let base = AppPaths::at(root);
    (AgentProfileStore::open(&base), base)
}

fn add(store: &AgentProfileStore, id: &str, kind: AgentProfileKind) {
    store
        .create(AgentProfile::new(id, id, kind).unwrap())
        .unwrap();
}

#[test]
fn rejects_traversal_and_bad_ids() {
    for bad in ["", "..", "a/b", "../x", "A", "a b", "a.b", &"x".repeat(100)] {
        assert_eq!(validate_id(bad), Err(ProfileError::InvalidId), "{bad}");
    }
    assert!(validate_id("work-1_a").is_ok());
    assert_eq!(
        AgentProfile::new("ok", "  ", AgentProfileKind::Work),
        Err(ProfileError::InvalidName)
    );
}

#[test]
fn profiles_have_isolated_dirs_and_namespaces() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, _) = store(root.path());
    add(&profiles, "alpha", AgentProfileKind::Personal);
    add(&profiles, "beta", AgentProfileKind::Work);
    let alpha = profiles.paths_for("alpha").unwrap();
    let beta = profiles.paths_for("beta").unwrap();
    assert_ne!(alpha.memory_dir(), beta.memory_dir());
    assert_ne!(alpha.skills_dir(), beta.skills_dir());
    assert_ne!(alpha.settings_file(), beta.settings_file());
    assert_ne!(alpha.vault_namespace, beta.vault_namespace);
    assert_ne!(alpha.app.secrets_file(), beta.app.secrets_file());
    assert!(alpha.root.starts_with(root.path()));
    assert!(alpha.memory_dir().is_dir());
    assert_eq!(
        profiles.create(AgentProfile::new("alpha", "x", AgentProfileKind::Work).unwrap()),
        Err(ProfileError::Duplicate)
    );
    assert_eq!(profiles.paths_for("../alpha"), Err(ProfileError::InvalidId));
    assert_eq!(profiles.paths_for("ghost"), Err(ProfileError::NotFound));
}

#[test]
fn work_and_personal_use_separate_browser_sessions() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, _) = store(root.path());
    add(&profiles, "home", AgentProfileKind::Personal);
    add(&profiles, "office", AgentProfileKind::Work);
    let home = profiles.paths_for("home").unwrap().browser_session_dir;
    let office = profiles.paths_for("office").unwrap().browser_session_dir;
    assert_ne!(home, office);
    assert!(office.to_string_lossy().contains("work"));
    assert!(home.to_string_lossy().contains("personal"));
}

#[test]
fn settings_fall_back_to_defaults_and_stay_per_profile() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, _) = store(root.path());
    add(&profiles, "alpha", AgentProfileKind::Personal);
    add(&profiles, "beta", AgentProfileKind::Work);
    assert_eq!(
        profiles.settings_for("alpha").unwrap(),
        AgentSettings::default()
    );
    let custom = AgentSettings {
        agent_max_steps: 7,
        ..AgentSettings::default()
    };
    save_settings(&profiles.paths_for("alpha").unwrap().app, &custom).unwrap();
    assert_eq!(profiles.settings_for("alpha").unwrap().agent_max_steps, 7);
    assert_eq!(
        profiles.settings_for("beta").unwrap(),
        AgentSettings::default()
    );
}

#[test]
fn active_profile_persists_across_reopen() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, base) = store(root.path());
    assert!(profiles.active().is_none());
    add(&profiles, "alpha", AgentProfileKind::Personal);
    add(&profiles, "beta", AgentProfileKind::Work);
    profiles.switch_to("beta", None, NOW).unwrap();
    let reopened = AgentProfileStore::open(&base);
    assert_eq!(reopened.active().unwrap().id, "beta");
    assert_eq!(
        reopened.active_paths().unwrap().vault_namespace,
        "profile-beta"
    );
    assert_eq!(
        reopened.switch_to("ghost", None, NOW),
        Err(ProfileError::NotFound)
    );
}

#[test]
fn leaving_child_profile_requires_parent_session() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, base) = store(root.path());
    let parental = ParentalStore::open(&base);
    add(&profiles, "kid", AgentProfileKind::Child);
    add(&profiles, "work", AgentProfileKind::Work);
    add(&profiles, "mum", AgentProfileKind::Parent);
    assert_eq!(
        profiles.switch_to("kid", None, NOW),
        Err(ProfileError::Parental(ParentalError::NoPinSet))
    );
    parental.set_initial_pin(PIN).unwrap();
    profiles.switch_to("kid", None, NOW).unwrap();
    assert_eq!(parental.active(), ProfileKind::Child);

    assert_eq!(
        profiles.switch_to("work", None, NOW),
        Err(ProfileError::ParentRequired)
    );
    assert_eq!(profiles.active().unwrap().id, "kid");

    let session = parental.verify_for_session(PIN, NOW).unwrap();
    assert_eq!(parental.active(), ProfileKind::Child);
    assert_eq!(
        profiles.switch_to("work", Some(&session), AFTER_EXPIRY),
        Err(ProfileError::Parental(ParentalError::SessionRequired))
    );
    profiles.switch_to("work", Some(&session), NOW).unwrap();
    assert_eq!(profiles.active().unwrap().id, "work");
    assert_eq!(parental.active(), ProfileKind::Parent);

    profiles.switch_to("kid", None, NOW).unwrap();
    profiles.switch_to("mum", Some(&session), NOW).unwrap();
    assert_eq!(parental.active(), ProfileKind::Parent);
}

#[test]
fn entering_parent_profile_requires_session_from_any_profile() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, base) = store(root.path());
    let parental = ParentalStore::open(&base);
    parental.set_initial_pin(PIN).unwrap();
    add(&profiles, "home", AgentProfileKind::Personal);
    add(&profiles, "mum", AgentProfileKind::Parent);
    profiles.switch_to("home", None, NOW).unwrap();
    assert_eq!(
        profiles.switch_to("mum", None, NOW),
        Err(ProfileError::ParentRequired)
    );
}
