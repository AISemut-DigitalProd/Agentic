#[path = "support/memory_backend.rs"]
mod memory_backend;

use std::os::unix::fs::PermissionsExt;

use agentic_core::settings::{AppPaths, Secrets, load_secrets, save_secrets};
use agentic_core::vault::{FileBackend, SecretBackend, Vault};
use memory_backend::MemoryBackend;

const KEY_ALPHA: &str = "model:alpha";
const KEY_BETA: &str = "model:beta";
const VALUE_OLD: &str = "old-value";
const VALUE_NEW: &str = "new-value";
const VALUE_OTHER: &str = "other-value";
const PRIVATE_FILE_MODE: u32 = 0o600;
const PERMISSION_MASK: u32 = 0o777;
const CORRUPT_TEXT: &str = "{not json";

fn secrets_of(entries: &[(&str, &str)]) -> Secrets {
    let mut secrets = Secrets::default();
    for (key, value) in entries {
        secrets.set(key.to_string(), value.to_string());
    }
    secrets
}

fn json_of(entries: &[(&str, &str)]) -> String {
    serde_json::to_string(&secrets_of(entries)).unwrap()
}

fn vault_with(primary: &MemoryBackend, file: &FileBackend) -> Vault {
    Vault::new(Some(Box::new(primary.clone())), Box::new(file.clone()))
}

fn file_backend(dir: &tempfile::TempDir) -> FileBackend {
    FileBackend::new(dir.path().join("secrets.json"))
}

#[test]
fn save_goes_to_primary_and_leaves_no_file() {
    let dir = tempfile::tempdir().unwrap();
    let primary = MemoryBackend::default();
    let file = file_backend(&dir);
    let vault = vault_with(&primary, &file);
    vault.save(&secrets_of(&[(KEY_ALPHA, VALUE_NEW)])).unwrap();
    assert!(primary.snapshot().unwrap().contains(VALUE_NEW));
    assert!(file.read().unwrap().is_none());
    assert!(!vault_with(&primary, &file).holds_plaintext());
    assert_eq!(vault.load().get(KEY_ALPHA), Some(VALUE_NEW));
}

#[test]
fn existing_file_is_migrated_once_into_primary() {
    let dir = tempfile::tempdir().unwrap();
    let primary = MemoryBackend::default();
    let file = file_backend(&dir);
    file.write(&json_of(&[(KEY_ALPHA, VALUE_OLD)])).unwrap();
    let vault = vault_with(&primary, &file);
    assert_eq!(vault.load().get(KEY_ALPHA), Some(VALUE_OLD));
    assert!(primary.snapshot().unwrap().contains(VALUE_OLD));
    assert!(file.read().unwrap().is_none());
    assert_eq!(vault.load().get(KEY_ALPHA), Some(VALUE_OLD));
}

#[test]
fn migration_keeps_primary_entries_and_prefers_file_updates() {
    let dir = tempfile::tempdir().unwrap();
    let primary =
        MemoryBackend::contents(&json_of(&[(KEY_ALPHA, VALUE_OLD), (KEY_BETA, VALUE_OTHER)]));
    let file = file_backend(&dir);
    file.write(&json_of(&[(KEY_ALPHA, VALUE_NEW)])).unwrap();
    let loaded = vault_with(&primary, &file).load();
    assert_eq!(loaded.get(KEY_ALPHA), Some(VALUE_NEW));
    assert_eq!(loaded.get(KEY_BETA), Some(VALUE_OTHER));
}

#[test]
fn unavailable_primary_falls_back_to_private_file() {
    let dir = tempfile::tempdir().unwrap();
    let primary = MemoryBackend::unavailable();
    let file = file_backend(&dir);
    let vault = vault_with(&primary, &file);
    vault.save(&secrets_of(&[(KEY_ALPHA, VALUE_NEW)])).unwrap();
    let path = dir.path().join("secrets.json");
    let mode = std::fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & PERMISSION_MASK, PRIVATE_FILE_MODE);
    assert_eq!(vault.load().get(KEY_ALPHA), Some(VALUE_NEW));
    assert!(vault.holds_plaintext());
}

#[test]
fn fallback_file_is_migrated_when_primary_returns() {
    let dir = tempfile::tempdir().unwrap();
    let file = file_backend(&dir);
    let down = vault_with(&MemoryBackend::unavailable(), &file);
    down.save(&secrets_of(&[(KEY_ALPHA, VALUE_NEW)])).unwrap();
    let primary = MemoryBackend::default();
    let loaded = vault_with(&primary, &file).load();
    assert_eq!(loaded.get(KEY_ALPHA), Some(VALUE_NEW));
    assert!(primary.snapshot().unwrap().contains(VALUE_NEW));
    assert!(file.read().unwrap().is_none());
}

#[test]
fn corrupt_file_is_left_untouched_during_migration() {
    let dir = tempfile::tempdir().unwrap();
    let primary = MemoryBackend::contents(&json_of(&[(KEY_BETA, VALUE_OTHER)]));
    let file = file_backend(&dir);
    file.write(CORRUPT_TEXT).unwrap();
    let loaded = vault_with(&primary, &file).load();
    assert_eq!(loaded.get(KEY_BETA), Some(VALUE_OTHER));
    assert_eq!(file.read().unwrap().as_deref(), Some(CORRUPT_TEXT));
}

#[test]
fn temp_roots_never_use_the_real_keyring() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path());
    save_secrets(&paths, &secrets_of(&[(KEY_ALPHA, VALUE_NEW)])).unwrap();
    assert!(paths.secrets_file().exists());
    assert_eq!(load_secrets(&paths).get(KEY_ALPHA), Some(VALUE_NEW));
}
