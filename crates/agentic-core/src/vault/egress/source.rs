use std::sync::{Arc, Mutex};

use super::super::generation;
use crate::settings::Secrets;
use crate::vault::Vault;

pub trait CredentialSource: Send + Sync {
    fn fetch(&self, secret_name: &str) -> Option<String>;
}

pub struct VaultCredentialSource {
    vault: Arc<Vault>,
}

impl VaultCredentialSource {
    pub fn new(vault: Arc<Vault>) -> Self {
        Self { vault }
    }
}

impl CredentialSource for VaultCredentialSource {
    fn fetch(&self, secret_name: &str) -> Option<String> {
        lookup(&self.vault.load(), secret_name)
    }
}

pub struct CachedVaultSource {
    vault: Arc<Vault>,
    snapshot: Mutex<Option<(u64, Secrets)>>,
}

impl CachedVaultSource {
    pub fn new(vault: Arc<Vault>) -> Self {
        Self {
            vault,
            snapshot: Mutex::new(None),
        }
    }

    pub fn invalidate(&self) {
        if let Ok(mut snapshot) = self.snapshot.lock() {
            *snapshot = None;
        }
    }
}

impl CredentialSource for CachedVaultSource {
    fn fetch(&self, secret_name: &str) -> Option<String> {
        let mut snapshot = self.snapshot.lock().ok()?;
        let generation = generation::current();
        let fresh = matches!(&*snapshot, Some((cached, _)) if *cached == generation);
        if !fresh {
            *snapshot = Some((generation, self.vault.load()));
        }
        let (_, secrets) = snapshot.as_ref()?;
        lookup(secrets, secret_name)
    }
}

fn lookup(secrets: &Secrets, secret_name: &str) -> Option<String> {
    secrets
        .get(secret_name)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}
