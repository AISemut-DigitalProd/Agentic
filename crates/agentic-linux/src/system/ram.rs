use std::fs;
use std::path::PathBuf;

use agentic_core::llm::RamMonitor;
use agentic_core::llm::parse_meminfo_available_mb;

pub const MEMINFO_PATH: &str = "/proc/meminfo";

#[derive(Debug, Clone)]
pub struct ProcMemInfo {
    path: PathBuf,
}

impl ProcMemInfo {
    pub fn new() -> Self {
        Self::at(MEMINFO_PATH)
    }

    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl Default for ProcMemInfo {
    fn default() -> Self {
        Self::new()
    }
}

impl RamMonitor for ProcMemInfo {
    fn free_mb(&self) -> Option<u64> {
        #[cfg(target_os = "macos")]
        if self.path == std::path::Path::new(MEMINFO_PATH) {
            return agentic_core::llm::MeminfoRam.free_mb();
        }
        let text = fs::read_to_string(&self.path).ok()?;
        parse_meminfo_available_mb(&text)
    }
}
