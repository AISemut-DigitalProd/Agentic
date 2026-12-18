use std::fs;
use std::path::{Path, PathBuf};

use super::entries::{bullet_list, clean_entry, read_entries, render_entries};
use super::target::MemoryTarget;
use crate::settings::write_private;

const USER_HEADER: &str = "=== USER PROFILE (USER.md) ===\n";
const MEMORY_HEADER: &str = "=== CURATED MEMORY (MEMORY.md) ===\n";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryStore {
    dir: PathBuf,
}

impl MemoryStore {
    pub fn at(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn path(&self, target: MemoryTarget) -> PathBuf {
        self.dir.join(target.filename())
    }

    pub fn list(&self, target: MemoryTarget) -> Vec<String> {
        read_entries(&self.path(target))
    }

    pub fn add(&self, target: MemoryTarget, text: &str) -> Result<String, String> {
        let title = target.filename();
        let clean = clean_entry(text);
        if clean.is_empty() {
            return Err("Teks memori kosong.".into());
        }
        let mut entries = self.list(target);
        if entries
            .iter()
            .any(|entry| entry.eq_ignore_ascii_case(&clean))
        {
            return Ok(format!("Sudah tersimpan di {title}: {clean}"));
        }
        entries.push(clean.clone());
        self.write(target, &entries)?;
        Ok(format!("Disimpan ke {title}: {clean}"))
    }

    pub fn replace(
        &self,
        target: MemoryTarget,
        old_match: &str,
        new_text: &str,
    ) -> Result<String, String> {
        let title = target.filename();
        let needle = old_match.trim().to_lowercase();
        let replacement = clean_entry(new_text);
        if needle.is_empty() || replacement.is_empty() {
            return Err("Parameters 'old_text' and 'text' are required.".into());
        }
        let mut entries = self.list(target);
        let Some(index) = entries
            .iter()
            .position(|entry| entry.to_lowercase().contains(&needle))
        else {
            return Err(format!("No entry matching '{old_match}' in {title}."));
        };
        entries[index] = replacement.clone();
        self.write(target, &entries)?;
        Ok(format!("Diperbarui di {title}: {replacement}"))
    }

    pub fn remove(&self, target: MemoryTarget, match_text: &str) -> Result<String, String> {
        let title = target.filename();
        let needle = match_text.trim().to_lowercase();
        if needle.is_empty() {
            return Err("Parameter 'old_text' / 'text' wajib diisi.".into());
        }
        let mut entries = self.list(target);
        let before = entries.len();
        entries.retain(|entry| !entry.to_lowercase().contains(&needle));
        if entries.len() == before {
            return Err(format!("No entry matches '{match_text}' in {title}."));
        }
        self.write(target, &entries)?;
        Ok(format!(
            "Deleted {} entries from {title}.",
            before - entries.len()
        ))
    }

    pub fn remove_at(&self, target: MemoryTarget, index: usize) -> Result<String, String> {
        let mut entries = self.list(target);
        if index >= entries.len() {
            return Err(format!("No memory entry at position {index}."));
        }
        let removed = entries.remove(index);
        self.write(target, &entries)?;
        Ok(removed)
    }

    pub fn clear(&self, target: MemoryTarget) -> Result<(), String> {
        self.write(target, &[])
    }

    pub fn prompt_block(&self) -> String {
        let user = self.list(MemoryTarget::User);
        let memory = self.list(MemoryTarget::Memory);
        let mut out = String::new();
        if !user.is_empty() {
            out.push_str(USER_HEADER);
            out.push_str(&bullet_list(&user));
        }
        if !memory.is_empty() {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(MEMORY_HEADER);
            out.push_str(&bullet_list(&memory));
        }
        out
    }

    fn write(&self, target: MemoryTarget, entries: &[String]) -> Result<(), String> {
        let body = render_entries(target.filename(), entries, target.budget())?;
        save(&self.path(target), &body)
    }
}

fn save(path: &Path, body: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    write_private(path, body).map_err(|error| error.to_string())
}
