use std::fs;
use std::io;

use super::error::ProfileError;
use super::migrate_copy::copy_missing;
use super::paths::{AGENTS_DIR, ProfilePaths};
use super::profile::{AgentProfile, AgentProfileKind};
use super::store::{AgentProfileStore, storage};
use super::vault::profile_vault;
use crate::settings::AppPaths;
use crate::vault::Vault;

pub const DEFAULT_PROFILE_ID: &str = "personal";
pub const DEFAULT_PROFILE_NAME: &str = "Personal";
const SECRETS_FILE_NAME: &str = "secrets.json";

pub fn ensure_default_profile(base: &AppPaths) -> Result<AgentProfile, ProfileError> {
    let store = AgentProfileStore::open(base);
    if store.list().is_empty() {
        create_default(&store, base)?;
    }
    activate_if_none(&store)
}

fn create_default(store: &AgentProfileStore, base: &AppPaths) -> Result<(), ProfileError> {
    let profile = AgentProfile::new(
        DEFAULT_PROFILE_ID,
        DEFAULT_PROFILE_NAME,
        AgentProfileKind::Personal,
    )?;
    let paths = ProfilePaths::resolve(base, &profile);
    copy_single_user_data(base, &paths).map_err(storage)?;
    copy_secrets(base, &paths).map_err(storage)?;
    store.create(profile).map(|_| ())
}

fn activate_if_none(store: &AgentProfileStore) -> Result<AgentProfile, ProfileError> {
    if let Some(active) = store.active() {
        return Ok(active);
    }
    let first = store
        .list()
        .into_iter()
        .next()
        .ok_or(ProfileError::NotFound)?;
    store.switch_to(&first.id, None, 0)
}

fn copy_single_user_data(base: &AppPaths, target: &ProfilePaths) -> io::Result<()> {
    if !base.data_dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(&base.data_dir)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == AGENTS_DIR || name == SECRETS_FILE_NAME {
            continue;
        }
        copy_missing(&entry.path(), &target.app.data_dir.join(name))?;
    }
    Ok(())
}

fn copy_secrets(base: &AppPaths, target: &ProfilePaths) -> io::Result<()> {
    let target_vault = profile_vault(target);
    let existing = target_vault.load();
    let mut secrets = Vault::for_paths(base).load();
    if secrets == Default::default() {
        return Ok(());
    }
    secrets.absorb(&existing);
    target_vault.save(&secrets)
}
