use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::store::MemoryStore;
use super::target::MemoryTarget;
use crate::settings::{create_private_dir, write_private};

pub const VISIT_HISTORY_FILE: &str = "visit-history.json";
const RECORDED_SCHEMES: [&str; 2] = ["http://", "https://"];
pub const MAX_VISITS: usize = 5000;
pub const MAX_VISIT_URL_CHARS: usize = 2048;
pub const MAX_VISIT_TITLE_CHARS: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Visit {
    pub url: String,
    pub title: String,
    pub visited_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisitHistory {
    file: PathBuf,
}

impl VisitHistory {
    pub fn in_dir(dir: &Path) -> Self {
        Self {
            file: dir.join(VISIT_HISTORY_FILE),
        }
    }

    pub fn record(&self, url: &str, title: &str) -> Result<(), String> {
        self.record_at(url, title, now_secs())
    }

    pub fn record_at(&self, url: &str, title: &str, visited_at: u64) -> Result<(), String> {
        if !is_recordable_url(url) {
            return Ok(());
        }
        let title = clip_chars(title.trim(), MAX_VISIT_TITLE_CHARS);
        let mut visits = self.load();
        match visits.last_mut() {
            Some(last) if last.url == url => {
                if !retitle_visit(last, title) {
                    return Ok(());
                }
            }
            _ => visits.push(Visit {
                url: url.to_string(),
                title,
                visited_at,
            }),
        }
        let excess = visits.len().saturating_sub(MAX_VISITS);
        visits.drain(..excess);
        self.save(&visits)
    }

    pub fn retitle(&self, url: &str, title: &str) -> Result<(), String> {
        let title = clip_chars(title.trim(), MAX_VISIT_TITLE_CHARS);
        let mut visits = self.load();
        let Some(visit) = visits.iter_mut().rev().find(|visit| visit.url == url) else {
            return Ok(());
        };
        if title.is_empty() || visit.title == title {
            return Ok(());
        }
        visit.title = title;
        self.save(&visits)
    }

    pub fn since(&self, since: u64, filter: &str, limit: usize) -> Vec<Visit> {
        let needle = filter.trim().to_lowercase();
        self.load()
            .into_iter()
            .rev()
            .filter(|visit| visit.visited_at >= since && visit_matches(visit, &needle))
            .take(limit)
            .collect()
    }

    fn load(&self) -> Vec<Visit> {
        fs::read_to_string(&self.file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    fn save(&self, visits: &[Visit]) -> Result<(), String> {
        save_private_json(&self.file, &visits)
    }
}

impl MemoryStore {
    pub fn visit_history(&self) -> VisitHistory {
        VisitHistory::in_dir(&memory_root(self))
    }
}

pub fn is_recordable_url(url: &str) -> bool {
    url.chars().count() <= MAX_VISIT_URL_CHARS
        && RECORDED_SCHEMES
            .iter()
            .any(|scheme| url.starts_with(scheme))
}

pub(super) fn memory_root(store: &MemoryStore) -> PathBuf {
    store
        .path(MemoryTarget::Memory)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

pub(super) fn clip_chars(text: &str, limit: usize) -> String {
    text.chars().take(limit).collect()
}

pub(super) fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

pub(super) fn save_private_json<T: Serialize + ?Sized>(
    file: &Path,
    value: &T,
) -> Result<(), String> {
    if let Some(parent) = file.parent() {
        create_private_dir(parent).map_err(|error| error.to_string())?;
    }
    let body = serde_json::to_string(value).map_err(|error| error.to_string())?;
    write_private(file, &body).map_err(|error| error.to_string())
}

fn retitle_visit(visit: &mut Visit, title: String) -> bool {
    if title.is_empty() || visit.title == title {
        return false;
    }
    visit.title = title;
    true
}

fn visit_matches(visit: &Visit, needle: &str) -> bool {
    needle.is_empty()
        || visit.url.to_lowercase().contains(needle)
        || visit.title.to_lowercase().contains(needle)
}
