use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::UNIX_EPOCH;

pub const STALE_FILE_STATE_ERROR: &str =
    "File changed by another agent since your last read; re-read the file before writing.";

type Stamp = u64;
type ReadKey = (String, PathBuf);

#[derive(Debug, Clone, PartialEq, Eq)]
struct WriteRecord {
    agent: String,
    stamp: Option<Stamp>,
}

#[derive(Debug, Default)]
struct GuardState {
    writers: HashMap<PathBuf, WriteRecord>,
    reads: HashMap<ReadKey, Stamp>,
    locks: HashMap<PathBuf, Arc<Mutex<()>>>,
}

#[derive(Debug, Clone, Default)]
pub struct FileStateGuard {
    state: Arc<Mutex<GuardState>>,
}

impl PartialEq for FileStateGuard {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.state, &other.state)
    }
}

impl Eq for FileStateGuard {}

impl FileStateGuard {
    pub fn record_read(&self, agent: &str, path: &Path) {
        let Some(stamp) = modified_stamp(path) else {
            return;
        };
        let key = canonical_key(path);
        let mut state = self.lock_state();
        state.reads.insert((agent.to_string(), key), stamp);
    }

    pub fn check_write(&self, agent: &str, path: &Path) -> Result<(), String> {
        if !path.exists() {
            return Ok(());
        }
        let key = canonical_key(path);
        let state = self.lock_state();
        let Some(record) = state.writers.get(&key) else {
            return Ok(());
        };
        if record.agent == agent {
            return Ok(());
        }
        let Some(written) = record.stamp else {
            return Err(STALE_FILE_STATE_ERROR.to_string());
        };
        match state.reads.get(&(agent.to_string(), key)) {
            Some(&seen) if seen >= written => Ok(()),
            _ => Err(STALE_FILE_STATE_ERROR.to_string()),
        }
    }

    pub fn record_write(&self, agent: &str, path: &Path) {
        let key = canonical_key(path);
        let stamp = modified_stamp(path);
        let mut state = self.lock_state();
        state.writers.insert(
            key.clone(),
            WriteRecord {
                agent: agent.to_string(),
                stamp,
            },
        );
        match stamp {
            Some(stamp) => {
                state.reads.insert((agent.to_string(), key), stamp);
            }
            None => {
                state.reads.remove(&(agent.to_string(), key));
            }
        }
    }

    pub fn guarded_write<T>(
        &self,
        agent: &str,
        path: &Path,
        write_fn: impl FnOnce() -> Result<T, String>,
    ) -> Result<T, String> {
        let key = canonical_key(path);
        let lock = self.path_lock(&key);
        let _held = lock.lock().unwrap_or_else(|poison| poison.into_inner());
        self.check_write(agent, path)?;
        let value = write_fn()?;
        self.record_write(agent, path);
        Ok(value)
    }

    fn path_lock(&self, key: &Path) -> Arc<Mutex<()>> {
        let mut state = self.lock_state();
        state.locks.entry(key.to_path_buf()).or_default().clone()
    }

    fn lock_state(&self) -> MutexGuard<'_, GuardState> {
        self.state
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }
}

fn canonical_key(path: &Path) -> PathBuf {
    if let Ok(resolved) = fs::canonicalize(path) {
        return resolved;
    }
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => fs::canonicalize(parent)
            .map(|resolved| resolved.join(name))
            .unwrap_or_else(|_| path.to_path_buf()),
        _ => path.to_path_buf(),
    }
}

fn modified_stamp(path: &Path) -> Option<Stamp> {
    fs::metadata(path)
        .ok()?
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|elapsed| elapsed.as_nanos() as Stamp)
}
