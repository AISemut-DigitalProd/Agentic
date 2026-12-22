use std::fs;
use std::path::Path;

use crate::files::{HINT_FILENAME, cap_hint};

pub const PERSONALITY_FILENAME: &str = "SOUL.md";
pub const PROJECT_HEADER: &str = "[Project context: AGENTS.md]";
pub const PERSONALITY_HEADER: &str = "[Agent personality: SOUL.md]";

pub fn load_project_block(workspace: &Path) -> Option<String> {
    load_block(
        &workspace.join(HINT_FILENAME),
        PROJECT_HEADER,
        HINT_FILENAME,
    )
}

pub fn load_personality_block(agent_config_dir: &Path) -> Option<String> {
    load_block(
        &agent_config_dir.join(PERSONALITY_FILENAME),
        PERSONALITY_HEADER,
        PERSONALITY_FILENAME,
    )
}

fn load_block(path: &Path, header: &str, display: &str) -> Option<String> {
    if !path.is_file() {
        return None;
    }
    let content = fs::read_to_string(path).ok()?;
    let content = content.trim();
    if content.is_empty() {
        return None;
    }
    Some(format!("{header}\n{}", cap_hint(content, display)))
}
