use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::settings::write_private;

const INDEX_FILE: &str = "index.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackedFile {
    pub path: PathBuf,
    pub existed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointEntry {
    pub step: u32,
    pub commit: String,
    pub files: Vec<TrackedFile>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointIndex {
    pub entries: Vec<CheckpointEntry>,
}

impl CheckpointIndex {
    pub fn load(run_dir: &Path) -> Self {
        fs::read_to_string(run_dir.join(INDEX_FILE))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, run_dir: &Path) -> io::Result<()> {
        let text = serde_json::to_string(self).map_err(io::Error::other)?;
        write_private(&run_dir.join(INDEX_FILE), &text)
    }

    pub fn commit_for_step(&self, step: u32) -> Option<&str> {
        self.entries
            .iter()
            .find(|entry| entry.step == step)
            .map(|entry| entry.commit.as_str())
    }

    pub fn earliest_per_path(&self, from_step: u32) -> Vec<(&CheckpointEntry, &TrackedFile)> {
        let mut seen: Vec<&Path> = Vec::new();
        let mut chosen = Vec::new();
        let mut entries: Vec<&CheckpointEntry> = self
            .entries
            .iter()
            .filter(|entry| entry.step >= from_step)
            .collect();
        entries.sort_by_key(|entry| entry.step);
        for entry in entries {
            for file in &entry.files {
                if seen.contains(&file.path.as_path()) {
                    continue;
                }
                seen.push(&file.path);
                chosen.push((entry, file));
            }
        }
        chosen
    }
}
