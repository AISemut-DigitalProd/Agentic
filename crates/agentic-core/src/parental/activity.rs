use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::error::ParentalError;
use super::store_io::{load_json, save_json};

const ACTIVITY_FILE: &str = "activity.json";
const KEPT_EVENTS: usize = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityKind {
    Question,
    Blocked,
    ApprovalRequested,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityEvent {
    pub at: u64,
    pub kind: ActivityKind,
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct ActivityFile {
    events: Vec<ActivityEvent>,
}

#[derive(Debug, Clone)]
pub struct ActivityLog {
    file: PathBuf,
}

impl ActivityLog {
    pub fn in_dir(dir: &Path) -> Self {
        Self {
            file: dir.join(ACTIVITY_FILE),
        }
    }

    pub fn record(&self, kind: ActivityKind, text: &str, at: u64) -> Result<(), ParentalError> {
        let mut log: ActivityFile = load_json(&self.file);
        log.events.push(ActivityEvent {
            at,
            kind,
            text: text.to_string(),
        });
        let excess = log.events.len().saturating_sub(KEPT_EVENTS);
        log.events.drain(..excess);
        save_json(&self.file, &log)
    }

    pub fn between(&self, from: u64, to: u64) -> Vec<ActivityEvent> {
        load_json::<ActivityFile>(&self.file)
            .events
            .into_iter()
            .filter(|event| event.at >= from && event.at < to)
            .collect()
    }
}
