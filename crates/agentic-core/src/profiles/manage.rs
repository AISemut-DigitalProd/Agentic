use std::fs;
use std::io;

use super::error::ProfileError;
use super::paths::ProfilePaths;
use super::profile::{AgentProfile, AgentProfileKind, validate_id};
use super::store::{AgentProfileStore, storage};
use super::vault::profile_vault;
use crate::parental::ParentSession;

impl AgentProfileStore {
    pub fn rename(&self, id: &str, display_name: &str) -> Result<AgentProfile, ProfileError> {
        validate_id(id)?;
        let renamed = AgentProfile::new(id, display_name, AgentProfileKind::Personal)?;
        let mut index = self.load();
        let profile = index
            .profiles
            .iter_mut()
            .find(|profile| profile.id == id)
            .ok_or(ProfileError::NotFound)?;
        profile.display_name = renamed.display_name;
        let updated = profile.clone();
        self.save(&index)?;
        Ok(updated)
    }

    pub fn change_kind(
        &self,
        id: &str,
        kind: AgentProfileKind,
        session: Option<&ParentSession>,
        now: u64,
    ) -> Result<AgentProfile, ProfileError> {
        validate_id(id)?;
        let mut index = self.load();
        let is_active = index.active.as_deref() == Some(id);
        let profile = index
            .profiles
            .iter_mut()
            .find(|profile| profile.id == id)
            .ok_or(ProfileError::NotFound)?;
        if profile.kind == kind {
            return Ok(profile.clone());
        }
        let was_child = profile.kind == AgentProfileKind::Child;
        let needs_parent = was_child || kind == AgentProfileKind::Parent;
        if needs_parent && session.is_none() {
            return Err(ProfileError::ParentRequired);
        }
        profile.kind = kind;
        let updated = profile.clone();
        if is_active {
            self.sync_parental(&updated, was_child, session, now)?;
        }
        self.save(&index)?;
        Ok(updated)
    }

    pub fn delete(&self, id: &str) -> Result<(), ProfileError> {
        validate_id(id)?;
        let mut index = self.load();
        let position = index
            .profiles
            .iter()
            .position(|profile| profile.id == id)
            .ok_or(ProfileError::NotFound)?;
        if index.active.as_deref() == Some(id) {
            return Err(ProfileError::ActiveProfile);
        }
        if index.profiles.len() <= 1 {
            return Err(ProfileError::LastProfile);
        }
        let removed = index.profiles.remove(position);
        self.save(&index)?;
        self.erase_data(&removed)
    }

    fn erase_data(&self, profile: &AgentProfile) -> Result<(), ProfileError> {
        let paths = ProfilePaths::resolve(&self.base, profile);
        profile_vault(&paths).erase().map_err(storage)?;
        remove_dir_if_present(&paths.root).map_err(storage)?;
        remove_dir_if_present(&paths.browser_session_dir).map_err(storage)
    }
}

fn remove_dir_if_present(path: &std::path::Path) -> io::Result<()> {
    match fs::remove_dir_all(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
