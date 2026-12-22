use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::error::ProfileError;
use super::paths::{AGENTS_DIR, ProfilePaths};
use super::profile::{AgentProfile, AgentProfileKind, validate_id};
use crate::parental::{ParentSession, ProfileStore as ParentalStore};
use crate::settings::{AgentSettings, AppPaths, create_private_dir, load_settings, write_private};

const INDEX_FILE: &str = "index.json";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(super) struct Index {
    pub(super) profiles: Vec<AgentProfile>,
    pub(super) active: Option<String>,
}

impl Index {
    pub(super) fn active_profile(&self) -> Option<&AgentProfile> {
        let id = self.active.as_ref()?;
        self.profiles.iter().find(|profile| &profile.id == id)
    }
}

#[derive(Debug, Clone)]
pub struct AgentProfileStore {
    pub(super) base: AppPaths,
}

pub(super) fn storage(error: impl ToString) -> ProfileError {
    ProfileError::Storage(error.to_string())
}

impl AgentProfileStore {
    pub fn open(base: &AppPaths) -> Self {
        Self { base: base.clone() }
    }

    pub fn list(&self) -> Vec<AgentProfile> {
        self.load().profiles
    }

    pub fn get(&self, id: &str) -> Option<AgentProfile> {
        self.list().into_iter().find(|profile| profile.id == id)
    }

    pub fn active(&self) -> Option<AgentProfile> {
        self.load().active_profile().cloned()
    }

    pub fn create(&self, profile: AgentProfile) -> Result<ProfilePaths, ProfileError> {
        validate_id(&profile.id)?;
        let mut index = self.load();
        if index.profiles.iter().any(|known| known.id == profile.id) {
            return Err(ProfileError::Duplicate);
        }
        let paths = ProfilePaths::resolve(&self.base, &profile);
        create_private_dir(&paths.app.data_dir).map_err(storage)?;
        create_private_dir(&paths.app.config_dir).map_err(storage)?;
        index.profiles.push(profile);
        self.save(&index)?;
        Ok(paths)
    }

    pub fn paths_for(&self, id: &str) -> Result<ProfilePaths, ProfileError> {
        validate_id(id)?;
        let profile = self.get(id).ok_or(ProfileError::NotFound)?;
        Ok(ProfilePaths::resolve(&self.base, &profile))
    }

    pub fn active_paths(&self) -> Option<ProfilePaths> {
        let profile = self.active()?;
        Some(ProfilePaths::resolve(&self.base, &profile))
    }

    pub fn settings_for(&self, id: &str) -> Result<AgentSettings, ProfileError> {
        Ok(load_settings(&self.paths_for(id)?.app))
    }

    pub fn switch_to(
        &self,
        id: &str,
        session: Option<&ParentSession>,
        now: u64,
    ) -> Result<AgentProfile, ProfileError> {
        validate_id(id)?;
        let mut index = self.load();
        let target = index
            .profiles
            .iter()
            .find(|profile| profile.id == id)
            .cloned()
            .ok_or(ProfileError::NotFound)?;
        let leaving_child = index
            .active_profile()
            .is_some_and(|current| current.kind == AgentProfileKind::Child);
        self.sync_parental(&target, leaving_child, session, now)?;
        index.active = Some(target.id.clone());
        self.save(&index)?;
        Ok(target)
    }

    pub(super) fn sync_parental(
        &self,
        target: &AgentProfile,
        leaving_child: bool,
        session: Option<&ParentSession>,
        now: u64,
    ) -> Result<(), ProfileError> {
        let parental = ParentalStore::open(&self.base);
        if target.kind == AgentProfileKind::Child {
            return Ok(parental.switch_to_child()?);
        }
        let needs_parent = leaving_child || target.kind == AgentProfileKind::Parent;
        if !needs_parent {
            return Ok(());
        }
        let session = session.ok_or(ProfileError::ParentRequired)?;
        Ok(parental.resume_parent(session, now)?)
    }

    fn index_file(&self) -> PathBuf {
        self.base.data_dir.join(AGENTS_DIR).join(INDEX_FILE)
    }

    pub(super) fn load(&self) -> Index {
        fs::read_to_string(self.index_file())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub(super) fn save(&self, index: &Index) -> Result<(), ProfileError> {
        let file = self.index_file();
        if let Some(parent) = file.parent() {
            create_private_dir(parent).map_err(storage)?;
        }
        let text = serde_json::to_string_pretty(index).map_err(storage)?;
        write_private(&file, &text).map_err(storage)
    }
}
