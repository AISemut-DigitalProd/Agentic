use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const SKILL_SOURCE: &str = "aisemut-agentic";
pub const NESTED_SKILL_FILE: &str = "SKILL.md";
const MARKDOWN_EXTENSION: &str = "md";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillEntry {
    pub name: String,
    pub source: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillLibrary {
    dir: PathBuf,
    ledger: PathBuf,
}

impl SkillLibrary {
    pub fn new(dir: PathBuf, ledger: PathBuf) -> Self {
        Self { dir, ledger }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn ledger_path(&self) -> &Path {
        &self.ledger
    }

    pub fn entries(&self) -> Vec<SkillEntry> {
        let Ok(items) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut seen = HashSet::new();
        let mut out: Vec<SkillEntry> = items
            .flatten()
            .filter_map(|item| skill_at(&item.path()))
            .filter(|entry| seen.insert(entry.name.clone()))
            .collect();
        let pinned = self.pinned_names();
        out.sort_by(|a, b| {
            pinned
                .contains(&b.name)
                .cmp(&pinned.contains(&a.name))
                .then_with(|| a.name.cmp(&b.name))
        });
        out
    }

    pub fn find(&self, name: &str) -> Option<SkillEntry> {
        let want = name.trim();
        if !is_safe_name(want) {
            return None;
        }
        let entries = self.entries();
        let lower = want.to_ascii_lowercase();
        entries
            .iter()
            .find(|entry| entry.name.eq_ignore_ascii_case(want))
            .or_else(|| {
                entries
                    .iter()
                    .find(|entry| entry.name.to_ascii_lowercase().contains(&lower))
            })
            .cloned()
    }

    pub fn file_for(&self, name: &str) -> Option<PathBuf> {
        if !is_safe_name(name) {
            return None;
        }
        let flat = self.dir.join(format!("{name}.{MARKDOWN_EXTENSION}"));
        if flat.exists() {
            return Some(flat);
        }
        let nested = self.dir.join(name).join(NESTED_SKILL_FILE);
        nested.exists().then_some(nested)
    }
}

pub fn is_safe_name(name: &str) -> bool {
    !name.is_empty() && !name.contains('/') && !name.contains('\\') && !name.contains("..")
}

fn skill_at(path: &Path) -> Option<SkillEntry> {
    if path.is_file()
        && path
            .extension()
            .is_some_and(|ext| ext == MARKDOWN_EXTENSION)
    {
        let name = path.file_stem()?.to_str()?;
        return Some(entry(name, path.to_path_buf()));
    }
    let nested = path.join(NESTED_SKILL_FILE);
    if path.is_dir() && nested.is_file() {
        let name = path.file_name()?.to_str()?;
        return Some(entry(name, nested));
    }
    None
}

fn entry(name: &str, path: PathBuf) -> SkillEntry {
    SkillEntry {
        name: name.to_string(),
        source: SKILL_SOURCE.to_string(),
        path,
    }
}
