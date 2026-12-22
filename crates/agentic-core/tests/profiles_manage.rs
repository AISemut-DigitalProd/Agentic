use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex};

use agentic_core::parental::ProfileStore as ParentalStore;
use agentic_core::profiles::{
    AgentProfile, AgentProfileKind, AgentProfileStore, ProfileError, ProfilePaths,
    profile_vault_with,
};
use agentic_core::settings::{AppPaths, Secrets};
use agentic_core::vault::SecretBackend;

const PIN: &str = "4827";
const NOW: u64 = 1_000;
const SECRET_KEY: &str = "api";
const SECRET_VALUE: &str = "value";

#[derive(Clone, Default)]
struct FakeBackend {
    stored: Arc<Mutex<Option<String>>>,
}

impl SecretBackend for FakeBackend {
    fn read(&self) -> io::Result<Option<String>> {
        Ok(self.stored.lock().unwrap().clone())
    }

    fn write(&self, contents: &str) -> io::Result<()> {
        *self.stored.lock().unwrap() = Some(contents.to_string());
        Ok(())
    }

    fn clear(&self) -> io::Result<()> {
        *self.stored.lock().unwrap() = None;
        Ok(())
    }
}

fn store(root: &Path) -> (AgentProfileStore, AppPaths) {
    let base = AppPaths::at(root);
    (AgentProfileStore::open(&base), base)
}

fn add(store: &AgentProfileStore, id: &str, kind: AgentProfileKind) -> ProfilePaths {
    store
        .create(AgentProfile::new(id, id, kind).unwrap())
        .unwrap()
}

fn sample_secrets() -> Secrets {
    let mut secrets = Secrets::default();
    secrets.set(SECRET_KEY.into(), SECRET_VALUE.into());
    secrets
}

#[test]
fn delete_refuses_active_last_and_unknown_profiles() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, _) = store(root.path());
    add(&profiles, "alpha", AgentProfileKind::Personal);
    profiles.switch_to("alpha", None, NOW).unwrap();
    assert_eq!(profiles.delete("alpha"), Err(ProfileError::ActiveProfile));
    add(&profiles, "beta", AgentProfileKind::Work);
    assert_eq!(profiles.delete("alpha"), Err(ProfileError::ActiveProfile));
    assert_eq!(profiles.delete("ghost"), Err(ProfileError::NotFound));
}

#[test]
fn delete_refuses_last_profile_when_inactive() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, _) = store(root.path());
    add(&profiles, "alpha", AgentProfileKind::Personal);
    let other = AppPaths::at(root.path());
    assert_eq!(
        AgentProfileStore::open(&other).delete("alpha"),
        Err(ProfileError::LastProfile)
    );
}

#[test]
fn delete_removes_profile_data_but_not_others() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, _) = store(root.path());
    let alpha = add(&profiles, "alpha", AgentProfileKind::Personal);
    let beta = add(&profiles, "beta", AgentProfileKind::Work);
    profiles.switch_to("alpha", None, NOW).unwrap();
    profiles.delete("beta").unwrap();
    assert!(!beta.root.exists());
    assert!(profiles.get("beta").is_none());
    assert!(profiles.get("alpha").is_some());
    assert!(alpha.root.exists());
}

#[test]
fn rename_updates_display_name_only() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, _) = store(root.path());
    add(&profiles, "alpha", AgentProfileKind::Personal);
    let renamed = profiles.rename("alpha", "  Home  ").unwrap();
    assert_eq!(renamed.display_name, "Home");
    assert_eq!(
        profiles.get("alpha").unwrap().kind,
        AgentProfileKind::Personal
    );
    assert_eq!(
        profiles.rename("alpha", " "),
        Err(ProfileError::InvalidName)
    );
    assert_eq!(profiles.rename("ghost", "x"), Err(ProfileError::NotFound));
}

#[test]
fn child_to_parent_requires_verified_session() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, base) = store(root.path());
    let parental = ParentalStore::open(&base);
    parental.set_initial_pin(PIN).unwrap();
    add(&profiles, "kid", AgentProfileKind::Child);
    assert_eq!(
        profiles.change_kind("kid", AgentProfileKind::Parent, None, NOW),
        Err(ProfileError::ParentRequired)
    );
    assert_eq!(profiles.get("kid").unwrap().kind, AgentProfileKind::Child);
    let session = parental.verify_for_session(PIN, NOW).unwrap();
    let updated = profiles
        .change_kind("kid", AgentProfileKind::Parent, Some(&session), NOW)
        .unwrap();
    assert_eq!(updated.kind, AgentProfileKind::Parent);
}

#[test]
fn promoting_to_parent_needs_a_session_but_other_changes_do_not() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, _) = store(root.path());
    add(&profiles, "home", AgentProfileKind::Personal);
    assert_eq!(
        profiles.change_kind("home", AgentProfileKind::Parent, None, NOW),
        Err(ProfileError::ParentRequired)
    );
    let work = profiles
        .change_kind("home", AgentProfileKind::Work, None, NOW)
        .unwrap();
    assert_eq!(work.kind, AgentProfileKind::Work);
    let unchanged = profiles
        .change_kind("home", AgentProfileKind::Work, None, NOW)
        .unwrap();
    assert_eq!(unchanged.kind, AgentProfileKind::Work);
}

#[test]
fn profile_secrets_use_primary_backend_and_stay_namespaced() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, _) = store(root.path());
    let alpha = add(&profiles, "alpha", AgentProfileKind::Personal);
    let beta = add(&profiles, "beta", AgentProfileKind::Work);
    let alpha_keyring = FakeBackend::default();
    let vault = profile_vault_with(&alpha, Some(Box::new(alpha_keyring.clone())));
    vault.save(&sample_secrets()).unwrap();
    assert!(alpha_keyring.read().unwrap().is_some());
    assert_eq!(vault.load().get(SECRET_KEY), Some(SECRET_VALUE));
    let other = profile_vault_with(&beta, Some(Box::new(FakeBackend::default())));
    assert_eq!(other.load().get(SECRET_KEY), None);
    vault.erase().unwrap();
    assert!(alpha_keyring.read().unwrap().is_none());
}

#[test]
fn profile_secrets_fall_back_to_file_without_keyring() {
    let root = tempfile::tempdir().unwrap();
    let (profiles, _) = store(root.path());
    let alpha = add(&profiles, "alpha", AgentProfileKind::Personal);
    let vault = profile_vault_with(&alpha, None);
    vault.save(&sample_secrets()).unwrap();
    assert!(alpha.app.secrets_file().exists());
    assert_eq!(vault.load().get(SECRET_KEY), Some(SECRET_VALUE));
}
