use std::path::Path;

use super::paths::ProfilePaths;
use crate::settings::AppPaths;
use crate::vault::{
    FileBackend, KEYRING_SERVICE, KeyringBackend, SecretBackend, Vault, keyring_allowed,
};

pub fn profile_vault(paths: &ProfilePaths) -> Vault {
    let primary: Option<Box<dyn SecretBackend>> = if uses_real_keyring(&paths.root) {
        Some(Box::new(KeyringBackend::named(
            KEYRING_SERVICE,
            &paths.vault_namespace,
        )))
    } else {
        None
    };
    profile_vault_with(paths, primary)
}

pub fn profile_vault_with(paths: &ProfilePaths, primary: Option<Box<dyn SecretBackend>>) -> Vault {
    Vault::new(
        primary,
        Box::new(FileBackend::new(paths.app.secrets_file())),
    )
}

fn uses_real_keyring(profile_root: &Path) -> bool {
    keyring_allowed() && profile_root.starts_with(AppPaths::from_env().data_dir)
}
