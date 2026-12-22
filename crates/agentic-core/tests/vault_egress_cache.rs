use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use agentic_core::settings::Secrets;
use agentic_core::vault::{
    CachedVaultSource, CredentialSource, SecretBackend, Vault, vault_generation,
};

const SECRET_NAME: &str = "api_key";
const FIRST_VALUE: &str = "first-fake-value";
const SECOND_VALUE: &str = "second-fake-value";

static SERIAL: Mutex<()> = Mutex::new(());

#[derive(Clone, Default)]
struct CountingBackend {
    contents: Arc<Mutex<Option<String>>>,
    reads: Arc<AtomicUsize>,
}

impl SecretBackend for CountingBackend {
    fn read(&self) -> io::Result<Option<String>> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        Ok(self.contents.lock().unwrap().clone())
    }

    fn write(&self, contents: &str) -> io::Result<()> {
        *self.contents.lock().unwrap() = Some(contents.to_string());
        Ok(())
    }

    fn clear(&self) -> io::Result<()> {
        *self.contents.lock().unwrap() = None;
        Ok(())
    }
}

fn secrets_with(value: &str) -> Secrets {
    let mut secrets = Secrets::default();
    secrets.set(SECRET_NAME.into(), value.into());
    secrets
}

fn vault_with(backend: &CountingBackend, value: &str) -> Arc<Vault> {
    let vault = Vault::new(
        Some(Box::new(backend.clone())),
        Box::new(CountingBackend::default()),
    );
    vault.save(&secrets_with(value)).unwrap();
    Arc::new(vault)
}

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[test]
fn repeated_fetches_hit_the_cache() {
    let _guard = serial();
    let backend = CountingBackend::default();
    let source = CachedVaultSource::new(vault_with(&backend, FIRST_VALUE));
    assert_eq!(source.fetch(SECRET_NAME).as_deref(), Some(FIRST_VALUE));
    let reads_after_first = backend.reads.load(Ordering::SeqCst);
    for _ in 0..5 {
        assert_eq!(source.fetch(SECRET_NAME).as_deref(), Some(FIRST_VALUE));
    }
    assert_eq!(backend.reads.load(Ordering::SeqCst), reads_after_first);
}

#[test]
fn saving_the_vault_invalidates_the_cache() {
    let _guard = serial();
    let backend = CountingBackend::default();
    let vault = vault_with(&backend, FIRST_VALUE);
    let source = CachedVaultSource::new(vault.clone());
    assert_eq!(source.fetch(SECRET_NAME).as_deref(), Some(FIRST_VALUE));
    let generation_before = vault_generation();
    vault.save(&secrets_with(SECOND_VALUE)).unwrap();
    assert!(vault_generation() > generation_before);
    assert_eq!(source.fetch(SECRET_NAME).as_deref(), Some(SECOND_VALUE));
}

#[test]
fn erasing_the_vault_invalidates_the_cache() {
    let _guard = serial();
    let backend = CountingBackend::default();
    let vault = vault_with(&backend, FIRST_VALUE);
    let source = CachedVaultSource::new(vault.clone());
    assert_eq!(source.fetch(SECRET_NAME).as_deref(), Some(FIRST_VALUE));
    vault.erase().unwrap();
    assert_eq!(source.fetch(SECRET_NAME), None);
}

#[test]
fn explicit_invalidation_forces_a_reload() {
    let _guard = serial();
    let backend = CountingBackend::default();
    let source = CachedVaultSource::new(vault_with(&backend, FIRST_VALUE));
    assert_eq!(source.fetch(SECRET_NAME).as_deref(), Some(FIRST_VALUE));
    let reads_before = backend.reads.load(Ordering::SeqCst);
    source.invalidate();
    assert_eq!(source.fetch(SECRET_NAME).as_deref(), Some(FIRST_VALUE));
    assert!(backend.reads.load(Ordering::SeqCst) > reads_before);
}

#[test]
fn unknown_and_empty_secrets_resolve_to_none() {
    let _guard = serial();
    let backend = CountingBackend::default();
    let source = CachedVaultSource::new(vault_with(&backend, ""));
    assert_eq!(source.fetch(SECRET_NAME), None);
    assert_eq!(source.fetch("missing"), None);
}
