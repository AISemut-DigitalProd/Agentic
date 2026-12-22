use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::settings::write_private;

pub const STATE_FILE: &str = ".curator_state.json";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CuratorState {
    pub last_run_at: u64,
    pub run_count: u32,
    pub paused: bool,
}

pub fn state_path(skills_dir: &Path) -> PathBuf {
    skills_dir.join(STATE_FILE)
}

pub fn load_state(path: &Path) -> CuratorState {
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

pub fn save_state(path: &Path, state: &CuratorState) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let json = serde_json::to_string_pretty(state).map_err(|error| error.to_string())?;
    write_private(path, &json).map_err(|error| error.to_string())
}
