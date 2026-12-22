use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::diagnostics::{log_ai_error, path_error};
use crate::settings::write_private;

pub const USAGE_FILE: &str = ".usage.json";
pub const USAGE_SAVE_STAGE: &str = "curator.usage";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SkillState {
    #[default]
    Active,
    Stale,
    Archived,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageRecord {
    pub state: SkillState,
    pub pinned: bool,
    pub created_at: u64,
    pub last_used_at: u64,
    pub last_patched_at: u64,
    pub use_count: u32,
}

impl UsageRecord {
    pub fn latest_activity(&self) -> u64 {
        self.last_used_at.max(self.last_patched_at)
    }
}

pub type UsageMap = BTreeMap<String, UsageRecord>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageStore {
    path: PathBuf,
}

impl UsageStore {
    pub fn in_skills_dir(skills_dir: &std::path::Path) -> Self {
        Self {
            path: skills_dir.join(USAGE_FILE),
        }
    }

    pub fn load(&self) -> UsageMap {
        fs::read_to_string(&self.path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, usage: &UsageMap) {
        if let Err(error) = self.try_save(usage) {
            log_ai_error(USAGE_SAVE_STAGE, &path_error(&self.path, &error));
        }
    }

    pub fn record_use(&self, name: &str, now: u64) {
        self.update(name, now, |record| {
            record.use_count = record.use_count.saturating_add(1);
            record.last_used_at = now;
        });
    }

    pub fn record_patch(&self, name: &str, now: u64) {
        self.update(name, now, |record| record.last_patched_at = now);
    }

    pub fn set_pinned(&self, name: &str, pinned: bool, now: u64) {
        self.update(name, now, |record| record.pinned = pinned);
    }

    fn update(&self, name: &str, now: u64, change: impl FnOnce(&mut UsageRecord)) {
        let mut usage = self.load();
        change(usage.entry(name.to_string()).or_insert_with(|| fresh(now)));
        self.save(&usage);
    }

    fn try_save(&self, usage: &UsageMap) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let json = serde_json::to_string_pretty(usage).map_err(|error| error.to_string())?;
        write_private(&self.path, &json).map_err(|error| error.to_string())
    }
}

pub fn fresh(now: u64) -> UsageRecord {
    UsageRecord {
        created_at: now,
        ..UsageRecord::default()
    }
}
