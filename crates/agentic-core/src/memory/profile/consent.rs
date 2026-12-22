use std::fs;
use std::path::{Path, PathBuf};

use crate::memory::visit_history::save_private_json;

const CONSENT_FILE: &str = "profile-consent.json";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileConsent {
    file: PathBuf,
}

impl ProfileConsent {
    pub fn in_dir(dir: &Path) -> Self {
        Self {
            file: dir.join(CONSENT_FILE),
        }
    }

    pub fn is_granted(&self) -> bool {
        fs::read_to_string(&self.file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or(false)
    }

    pub fn set(&self, granted: bool) -> Result<(), String> {
        save_private_json(&self.file, &granted)
    }
}
