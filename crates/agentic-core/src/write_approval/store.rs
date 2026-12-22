use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::types::{PendingWrite, Subsystem, WriteOrigin};
use crate::checkpoint::unix_seconds;

const PENDING_DIR: &str = "pending";
const RECORD_EXTENSION: &str = "json";
const ID_LENGTH: usize = 8;

pub struct PendingStore {
    root: PathBuf,
}

fn is_valid_id(id: &str) -> bool {
    id.len() == ID_LENGTH && id.chars().all(|character| character.is_ascii_hexdigit())
}

fn new_id() -> io::Result<String> {
    let value = getrandom::u32().map_err(|error| io::Error::other(error.to_string()))?;
    Ok(format!("{value:0width$x}", width = ID_LENGTH))
}

impl PendingStore {
    pub fn new(home: &Path) -> Self {
        Self {
            root: home.join(PENDING_DIR),
        }
    }

    fn directory(&self, subsystem: Subsystem) -> PathBuf {
        self.root.join(subsystem.as_str())
    }

    fn record_path(&self, subsystem: Subsystem, id: &str) -> Option<PathBuf> {
        is_valid_id(id).then(|| {
            self.directory(subsystem)
                .join(format!("{id}.{RECORD_EXTENSION}"))
        })
    }

    pub fn stage_write(
        &self,
        subsystem: Subsystem,
        action: &str,
        summary: &str,
        origin: WriteOrigin,
        payload: Value,
    ) -> io::Result<PendingWrite> {
        let record = PendingWrite {
            id: new_id()?,
            subsystem,
            action: action.to_string(),
            summary: summary.to_string(),
            origin,
            created_at: unix_seconds(),
            payload,
        };
        fs::create_dir_all(self.directory(subsystem))?;
        let path = self
            .record_path(subsystem, &record.id)
            .ok_or_else(|| io::Error::other("invalid pending id"))?;
        fs::write(path, serde_json::to_vec_pretty(&record)?)?;
        Ok(record)
    }

    pub fn list_pending(&self, subsystem: Subsystem) -> Vec<PendingWrite> {
        let Ok(entries) = fs::read_dir(self.directory(subsystem)) else {
            return Vec::new();
        };
        let mut records: Vec<PendingWrite> = entries
            .flatten()
            .filter_map(|entry| fs::read(entry.path()).ok())
            .filter_map(|bytes| serde_json::from_slice(&bytes).ok())
            .collect();
        records
            .sort_by(|left, right| (left.created_at, &left.id).cmp(&(right.created_at, &right.id)));
        records
    }

    pub fn get_pending(&self, subsystem: Subsystem, id: &str) -> Option<PendingWrite> {
        let bytes = fs::read(self.record_path(subsystem, id)?).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    pub fn discard_pending(&self, subsystem: Subsystem, id: &str) -> bool {
        self.record_path(subsystem, id)
            .is_some_and(|path| fs::remove_file(path).is_ok())
    }

    pub fn pending_count(&self, subsystem: Subsystem) -> usize {
        self.list_pending(subsystem).len()
    }
}
