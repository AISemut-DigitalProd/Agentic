use std::fs;
use std::io;
use std::path::Path;

use super::state::PetState;

impl PetState {
    pub fn parse_and_validate(raw: &str) -> Self {
        let mut state = serde_json::from_str::<Self>(raw).unwrap_or_default();
        state.sanitize();
        state
    }

    pub fn load(path: &Path, now_secs: u64) -> Self {
        let mut state = match fs::read_to_string(path) {
            Ok(text) => Self::parse_and_validate(&text),
            Err(_) => Self::default(),
        };
        if state.last_updated_at.is_none() {
            state.last_updated_at = Some(now_secs);
        }
        state.tick(now_secs);
        state
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let json = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        fs::write(path, json)
    }
}
