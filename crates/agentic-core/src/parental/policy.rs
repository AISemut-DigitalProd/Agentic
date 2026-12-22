use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::error::ParentalError;
use super::filter::FilterSettings;
use super::quota::TimeLimits;
use super::session::ParentSession;
use super::store_io::{load_json, save_json};

const POLICY_FILE: &str = "policy.json";
pub const DEFAULT_APPROVAL_TTL_SECS: u64 = 900;
pub const DEFAULT_CHILD_AGE: u8 = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ParentalPolicy {
    pub filter: FilterSettings,
    pub limits: TimeLimits,
    pub approval_ttl_secs: u64,
    pub child_age: u8,
    pub study_mode: bool,
}

impl Default for ParentalPolicy {
    fn default() -> Self {
        Self {
            filter: FilterSettings::default(),
            limits: TimeLimits::default(),
            approval_ttl_secs: DEFAULT_APPROVAL_TTL_SECS,
            child_age: DEFAULT_CHILD_AGE,
            study_mode: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PolicyStore {
    file: PathBuf,
}

impl PolicyStore {
    pub fn in_dir(dir: &Path) -> Self {
        Self {
            file: dir.join(POLICY_FILE),
        }
    }

    pub fn load(&self) -> ParentalPolicy {
        load_json(&self.file)
    }

    pub fn update(
        &self,
        session: &ParentSession,
        now: u64,
        change: impl FnOnce(&mut ParentalPolicy),
    ) -> Result<ParentalPolicy, ParentalError> {
        session.ensure_valid(now)?;
        let mut policy = self.load();
        change(&mut policy);
        save_json(&self.file, &policy)?;
        Ok(policy)
    }
}
