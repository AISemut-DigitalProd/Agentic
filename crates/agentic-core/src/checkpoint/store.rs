use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use super::run_checkpoint::RunCheckpoint;
use crate::settings::write_private;

pub(super) const RUN_PREFIX: &str = "run-";
const RUN_EXTENSION: &str = "json";
pub(super) const RUN_SUFFIX: &str = ".json";

static LAST_STAMP: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunStore {
    dir: PathBuf,
}

impl RunStore {
    pub fn at(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn new_run_file(&self) -> PathBuf {
        self.dir
            .join(format!("{RUN_PREFIX}{}.{RUN_EXTENSION}", unique_millis()))
    }

    pub fn save(&self, path: &Path, checkpoint: &RunCheckpoint) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let text = checkpoint.to_json().map_err(io::Error::other)?;
        write_private(path, &text)
    }

    pub fn load(path: &Path) -> Option<RunCheckpoint> {
        let text = fs::read_to_string(path).ok()?;
        RunCheckpoint::from_json(&text).ok()
    }

    pub fn latest_unfinished(&self) -> Option<PathBuf> {
        self.runs_newest_first()
            .into_iter()
            .find(|(_, checkpoint)| !checkpoint.done)
            .map(|(path, _)| path)
    }

    pub(super) fn runs_newest_first(&self) -> Vec<(PathBuf, RunCheckpoint)> {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut runs: Vec<(PathBuf, RunCheckpoint)> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| is_run_file(path))
            .filter_map(|path| Self::load(&path).map(|checkpoint| (path, checkpoint)))
            .collect();
        runs.sort_by_key(|(path, checkpoint)| (checkpoint.at, path.clone()));
        runs.reverse();
        runs
    }
}

pub fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

fn unique_millis() -> u64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or_default();
    let mut last = LAST_STAMP.load(Ordering::SeqCst);
    loop {
        let next = now.max(last + 1);
        match LAST_STAMP.compare_exchange(last, next, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => return next,
            Err(actual) => last = actual,
        }
    }
}

pub(super) fn is_run_file(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    name.starts_with(RUN_PREFIX) && path.extension().is_some_and(|ext| ext == RUN_EXTENSION)
}
