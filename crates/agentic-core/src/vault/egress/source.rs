use std::sync::Arc;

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
        self.vault
            .load()
            .get(secret_name)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    }
}
