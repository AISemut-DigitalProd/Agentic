use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::store::MemoryStore;
use super::target::MemoryTarget;
use crate::settings::write_private;

pub const RETENTION_DISABLED: u32 = 0;
pub const MEMORY_STAMPS_FILE: &str = "memory_stamps.json";
const SECONDS_PER_DAY: u64 = 86_400;

type Stamps = BTreeMap<String, u64>;

impl MemoryStore {
    pub fn purge_older_than(&self, days: u32, now: u64) -> Result<usize, String> {
        if days == RETENTION_DISABLED {
            return Ok(0);
        }
        let max_age = u64::from(days) * SECONDS_PER_DAY;
        let entries = self.list(MemoryTarget::Memory);
        let old_stamps = read_stamps(&self.stamps_path());
        let stamps: Stamps = entries
            .iter()
            .map(|entry| (entry.clone(), *old_stamps.get(entry).unwrap_or(&now)))
            .collect();
        let expired: Vec<usize> = entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| now.saturating_sub(stamps[*entry]) >= max_age)
            .map(|(index, _)| index)
            .collect();
        for index in expired.iter().rev() {
            self.remove_at(MemoryTarget::Memory, *index)?;
        }
        let kept: Stamps = stamps
            .into_iter()
            .filter(|(_, stamp)| now.saturating_sub(*stamp) < max_age)
            .collect();
        write_stamps(&self.stamps_path(), &kept)?;
        Ok(expired.len())
    }

    fn stamps_path(&self) -> PathBuf {
        self.path(MemoryTarget::Memory)
            .with_file_name(MEMORY_STAMPS_FILE)
    }
}

fn read_stamps(path: &Path) -> Stamps {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn write_stamps(path: &Path, stamps: &Stamps) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let text = serde_json::to_string_pretty(stamps).map_err(|error| error.to_string())?;
    write_private(path, &text).map_err(|error| error.to_string())
}
