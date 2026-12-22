use std::fs;
use std::path::{Path, PathBuf};

use crate::memory::target::USER_CHAR_BUDGET;
use crate::memory::visit_history::save_private_json;

pub const SESSIONS_BETWEEN_TIDY: u32 = 10;
pub const TIDY_SIZE_PERCENT: usize = 80;
const PERCENT_DIVISOR: usize = 100;
const STATE_FILE: &str = "profile-tidy-state.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReminderPolicy {
    pub sessions_between_tidy: u32,
    pub size_limit_chars: usize,
}

impl Default for ReminderPolicy {
    fn default() -> Self {
        Self {
            sessions_between_tidy: SESSIONS_BETWEEN_TIDY,
            size_limit_chars: USER_CHAR_BUDGET * TIDY_SIZE_PERCENT / PERCENT_DIVISOR,
        }
    }
}

impl ReminderPolicy {
    pub fn is_due(&self, sessions_since_tidy: u32, profile_chars: usize) -> bool {
        if profile_chars == 0 {
            return false;
        }
        sessions_since_tidy >= self.sessions_between_tidy || profile_chars > self.size_limit_chars
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileReminderState {
    file: PathBuf,
}

impl ProfileReminderState {
    pub fn in_dir(dir: &Path) -> Self {
        Self {
            file: dir.join(STATE_FILE),
        }
    }

    pub fn sessions_since_tidy(&self) -> u32 {
        fs::read_to_string(&self.file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn record_session(&self) -> Result<u32, String> {
        let count = self.sessions_since_tidy().saturating_add(1);
        save_private_json(&self.file, &count)?;
        Ok(count)
    }

    pub fn reset(&self) -> Result<(), String> {
        save_private_json(&self.file, &0u32)
    }
}
