use std::fs;
use std::path::Path;

use super::header::parse_header;
use super::import::IMPORTED_FROM_KEY;
use super::library::{NESTED_SKILL_FILE, SkillEntry, SkillLibrary};
use crate::write_approval::PROVENANCE_KEY;

const FRONTMATTER_FENCE: &str = "---";
const UNKNOWN_PROVENANCE: &str = "manual";
pub const SKILL_NOT_FOUND: &str = "Skill not found";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillSummary {
    pub name: String,
    pub description: String,
    pub provenance: String,
    pub imported_from: Option<String>,
}

pub fn frontmatter_value(markdown: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}:");
    markdown
        .strip_prefix(FRONTMATTER_FENCE)?
        .lines()
        .skip(1)
        .take_while(|line| line.trim() != FRONTMATTER_FENCE)
        .find_map(|line| line.trim().strip_prefix(&prefix))
        .map(|value| value.trim().trim_matches('"').to_string())
}

fn summarize(entry: &SkillEntry) -> SkillSummary {
    let markdown = fs::read_to_string(&entry.path).unwrap_or_default();
    SkillSummary {
        name: entry.name.clone(),
        description: parse_header(&markdown).description,
        provenance: frontmatter_value(&markdown, PROVENANCE_KEY)
            .unwrap_or_else(|| UNKNOWN_PROVENANCE.to_string()),
        imported_from: frontmatter_value(&markdown, IMPORTED_FROM_KEY),
    }
}

impl SkillLibrary {
    pub fn summaries(&self) -> Vec<SkillSummary> {
        self.entries().iter().map(summarize).collect()
    }

    pub fn read_markdown(&self, name: &str) -> Result<String, String> {
        let entry = self.find(name).ok_or(SKILL_NOT_FOUND)?;
        fs::read_to_string(&entry.path).map_err(|error| error.to_string())
    }

    pub fn delete_skill(&self, name: &str) -> Result<String, String> {
        let entry = self.find(name).ok_or(SKILL_NOT_FOUND)?;
        remove_entry(&entry.path).map_err(|error| error.to_string())?;
        self.forget_stats(&entry.name);
        Ok(entry.name)
    }
}

fn remove_entry(file: &Path) -> std::io::Result<()> {
    let nested = file
        .file_name()
        .is_some_and(|name| name == NESTED_SKILL_FILE);
    match file.parent().filter(|_| nested) {
        Some(folder) => fs::remove_dir_all(folder),
        None => fs::remove_file(file),
    }
}
