use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;

use super::store::MemoryStore;
use super::target::MemoryTarget;

pub const EPISODE_LOG_FILE: &str = "agent-memory.jsonl";
const PRIVATE_FILE_MODE: u32 = 0o600;

impl MemoryStore {
    pub fn episode_log_path(&self) -> PathBuf {
        let memory_file = self.path(MemoryTarget::Memory);
        memory_file.parent().map_or_else(
            || PathBuf::from(EPISODE_LOG_FILE),
            |dir| dir.join(EPISODE_LOG_FILE),
        )
    }

    pub fn record_episode(&self, text: &str) -> std::io::Result<()> {
        let text = text.trim();
        if text.is_empty() {
            return Ok(());
        }
        let record = json!({"text": text, "at": now_secs()});
        let mut file = append_private(self.episode_log_path())?;
        writeln!(file, "{record}")
    }
}

fn append_private(path: PathBuf) -> std::io::Result<std::fs::File> {
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, PRIVATE_FILE_MODE);
    options.open(path)
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}
