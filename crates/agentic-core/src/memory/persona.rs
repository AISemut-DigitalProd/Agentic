use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const SOUL_FILE: &str = "SOUL.md";
pub const MEMORY_FILE: &str = "MEMORY.md";
pub const USER_FILE: &str = "USER.md";

const DEFAULT_SOUL: &str = "# SOUL.md\nYou are MochiAgent, a concise, proactive, security-conscious macOS native AI agent.\n";
const DEFAULT_MEMORY: &str = "# MEMORY.md\nLong-term curated knowledge, lessons learned, and active workflows.\n";
const DEFAULT_USER: &str = "# USER.md\nUser preferences, environment context, and communication style.\n";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonaDocs {
    pub profile: String,
    pub soul: String,
    pub memory: String,
    pub user: String,
}

pub struct PersonaStore {
    root: PathBuf,
}

impl PersonaStore {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn profile_dir(&self, profile: &str) -> PathBuf {
        let clean: String = profile
            .trim()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .take(32)
            .collect();
        let name = if clean.is_empty() { "default".into() } else { clean };
        self.root.join(name)
    }

    pub fn load(&self, profile: &str) -> PersonaDocs {
        let dir = self.profile_dir(profile);
        PersonaDocs {
            profile: dir.file_name().and_then(|s| s.to_str()).unwrap_or("default").into(),
            soul: read_or_default(&dir.join(SOUL_FILE), DEFAULT_SOUL),
            memory: read_or_default(&dir.join(MEMORY_FILE), DEFAULT_MEMORY),
            user: read_or_default(&dir.join(USER_FILE), DEFAULT_USER),
        }
    }

    pub fn save(&self, docs: &PersonaDocs) -> Result<(), String> {
        let dir = self.profile_dir(&docs.profile);
        fs::create_dir_all(&dir).map_err(|e| format!("persona dir error: {e}"))?;
        fs::write(dir.join(SOUL_FILE), &docs.soul).map_err(|e| e.to_string())?;
        fs::write(dir.join(MEMORY_FILE), &docs.memory).map_err(|e| e.to_string())?;
        fs::write(dir.join(USER_FILE), &docs.user).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn render_prompt_block(&self, profile: &str) -> String {
        let docs = self.load(profile);
        format!(
            "=== PERSONA ({}) ===\n{}\n\n{}\n\n{}",
            docs.profile,
            docs.soul.trim(),
            docs.user.trim(),
            docs.memory.trim()
        )
    }
}

fn read_or_default(path: &Path, fallback: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|_| fallback.to_string())
}
