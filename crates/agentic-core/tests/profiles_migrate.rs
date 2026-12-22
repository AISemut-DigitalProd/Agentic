use std::fs;

use agentic_core::profiles::{
    AgentProfile, AgentProfileKind, AgentProfileStore, ensure_default_profile,
};
use agentic_core::settings::{AppPaths, Secrets};
use agentic_core::vault::Vault;

const SETTINGS_TEXT: &str = "{\"marker\":1}";
const EDITED_SETTINGS_TEXT: &str = "{\"marker\":2}";
const NOTE_NAME: &str = "note.md";
const NOTE_TEXT: &str = "remember";
const SECRET_KEY: &str = "api";
const SECRET_VALUE: &str = "value";
const DEFAULT_ID: &str = "personal";

fn seed_single_user_data(base: &AppPaths) {
    fs::create_dir_all(base.memory_dir()).unwrap();
    fs::write(base.settings_file(), SETTINGS_TEXT).unwrap();
    fs::write(base.memory_dir().join(NOTE_NAME), NOTE_TEXT).unwrap();
    let mut secrets = Secrets::default();
    secrets.set(SECRET_KEY.into(), SECRET_VALUE.into());
    Vault::for_paths(base).save(&secrets).unwrap();
}

#[test]
fn migration_copies_single_user_data_into_personal_profile() {
    let root = tempfile::tempdir().unwrap();
    let base = AppPaths::at(root.path());
    seed_single_user_data(&base);
    let profile = ensure_default_profile(&base).unwrap();
    assert_eq!(profile.id, DEFAULT_ID);
    assert_eq!(profile.kind, AgentProfileKind::Personal);
    let store = AgentProfileStore::open(&base);
    assert_eq!(store.active().unwrap().id, DEFAULT_ID);
    let paths = store.paths_for(DEFAULT_ID).unwrap();
    assert_eq!(
        fs::read_to_string(paths.settings_file()).unwrap(),
        SETTINGS_TEXT
    );
    let note = paths.memory_dir().join(NOTE_NAME);
    assert_eq!(fs::read_to_string(note).unwrap(), NOTE_TEXT);
    assert_eq!(
        Vault::for_paths(&paths.app).load().get(SECRET_KEY),
        Some(SECRET_VALUE)
    );
}

#[test]
fn migration_leaves_original_data_in_place() {
    let root = tempfile::tempdir().unwrap();
    let base = AppPaths::at(root.path());
    seed_single_user_data(&base);
    ensure_default_profile(&base).unwrap();
    assert_eq!(
        fs::read_to_string(base.settings_file()).unwrap(),
        SETTINGS_TEXT
    );
    assert!(base.memory_dir().join(NOTE_NAME).exists());
    assert_eq!(
        Vault::for_paths(&base).load().get(SECRET_KEY),
        Some(SECRET_VALUE)
    );
}

#[test]
fn migration_is_idempotent_and_keeps_later_changes() {
    let root = tempfile::tempdir().unwrap();
    let base = AppPaths::at(root.path());
    seed_single_user_data(&base);
    ensure_default_profile(&base).unwrap();
    let paths = AgentProfileStore::open(&base)
        .paths_for(DEFAULT_ID)
        .unwrap();
    fs::write(paths.settings_file(), EDITED_SETTINGS_TEXT).unwrap();
    ensure_default_profile(&base).unwrap();
    assert_eq!(AgentProfileStore::open(&base).list().len(), 1);
    assert_eq!(
        fs::read_to_string(paths.settings_file()).unwrap(),
        EDITED_SETTINGS_TEXT
    );
}

#[test]
fn migration_on_empty_install_creates_profile_without_data() {
    let root = tempfile::tempdir().unwrap();
    let base = AppPaths::at(root.path());
    let profile = ensure_default_profile(&base).unwrap();
    assert_eq!(profile.id, DEFAULT_ID);
    let paths = AgentProfileStore::open(&base)
        .paths_for(DEFAULT_ID)
        .unwrap();
    assert!(!paths.settings_file().exists());
    assert!(!paths.app.secrets_file().exists());
}

#[test]
fn migration_keeps_existing_active_profile() {
    let root = tempfile::tempdir().unwrap();
    let base = AppPaths::at(root.path());
    ensure_default_profile(&base).unwrap();
    let store = AgentProfileStore::open(&base);
    let work = AgentProfile::new("work", "Work", AgentProfileKind::Work).unwrap();
    store.create(work).unwrap();
    store.switch_to("work", None, 0).unwrap();
    assert_eq!(ensure_default_profile(&base).unwrap().id, "work");
}
