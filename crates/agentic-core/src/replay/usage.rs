use std::fs;
use std::io;
use std::path::Path;

use super::store::ReplayStore;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunUsage {
    pub run_id: String,
    pub bytes: u64,
    pub newest_at: u64,
}

impl ReplayStore {
    pub fn usage(&self) -> Vec<RunUsage> {
        let Ok(entries) = fs::read_dir(self.dir()) else {
            return Vec::new();
        };
        entries
            .flatten()
            .filter(|entry| entry.path().is_dir())
            .filter_map(|entry| entry.file_name().into_string().ok())
            .map(|run_id| RunUsage {
                bytes: directory_bytes(&self.dir().join(&run_id)),
                newest_at: self.steps(&run_id).iter().map(|s| s.at).max().unwrap_or(0),
                run_id,
            })
            .collect()
    }

    pub fn remove_run(&self, run_id: &str) -> io::Result<()> {
        fs::remove_dir_all(self.run_dir(run_id)?)
    }
}

fn directory_bytes(dir: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .filter_map(|entry| entry.metadata().ok())
        .map(|meta| meta.len())
        .sum()
}
