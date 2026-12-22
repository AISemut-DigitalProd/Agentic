use std::path::PathBuf;

use super::profile::AgentProfile;
use crate::settings::AppPaths;

pub const AGENTS_DIR: &str = "agents";
const BROWSER_SESSIONS_DIR: &str = "browser-sessions";
const VAULT_NAMESPACE_PREFIX: &str = "profile-";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfilePaths {
    pub root: PathBuf,
    pub app: AppPaths,
    pub browser_session_dir: PathBuf,
    pub vault_namespace: String,
}

impl ProfilePaths {
    pub fn resolve(base: &AppPaths, profile: &AgentProfile) -> Self {
        let root = base.data_dir.join(AGENTS_DIR).join(&profile.id);
        let browser_session_dir = base
            .data_dir
            .join(BROWSER_SESSIONS_DIR)
            .join(profile.kind.browser_session_scope())
            .join(&profile.id);
        Self {
            app: AppPaths::at(&root),
            browser_session_dir,
            vault_namespace: format!("{VAULT_NAMESPACE_PREFIX}{}", profile.id),
            root,
        }
    }

    pub fn memory_dir(&self) -> PathBuf {
        self.app.memory_dir()
    }

    pub fn skills_dir(&self) -> PathBuf {
        self.app.skills_dir()
    }

    pub fn settings_file(&self) -> PathBuf {
        self.app.settings_file()
    }
}
