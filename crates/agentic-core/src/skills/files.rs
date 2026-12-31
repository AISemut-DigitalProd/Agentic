use std::fs;
use std::path::PathBuf;

use super::library::{SkillLibrary, is_safe_name};
use super::pin::SKILL_PINNED;
use crate::settings::write_private;

const SKILL_EXTENSION: &str = "md";

impl SkillLibrary {
    pub fn create(&self, name: &str, body: &str) -> Result<PathBuf, String> {
        let safe = file_slug(name);
        if safe.is_empty() {
            return Err("Skill name is empty".into());
        }
        fs::create_dir_all(self.dir()).map_err(|error| error.to_string())?;
        let path = self.dir().join(format!("{safe}.{SKILL_EXTENSION}"));
        let text = if body.trim().is_empty() {
            format!("# {name}\n\nWrite the steps the agent must follow.\n")
        } else {
            body.to_string()
        };
        write_private(&path, &text).map_err(|error| error.to_string())?;
        Ok(path)
    }

    pub fn delete(&self, name: &str) -> Result<(), String> {
        if !is_safe_name(name) {
            return Err("Invalid skill name".into());
        }
        if self.is_pinned(name) {
            return Err(SKILL_PINNED.into());
        }
        let path = self.dir().join(format!("{name}.{SKILL_EXTENSION}"));
        fs::remove_file(path).map_err(|error| error.to_string())?;
        self.forget_stats(name);
        Ok(())
    }
}

fn file_slug(name: &str) -> String {
    let kept: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ' ') {
                c
            } else {
                '-'
            }
        })
        .collect();
    kept.trim().replace(' ', "-").to_lowercase()
}
