#[cfg(not(target_os = "macos"))]
use std::fs;
use std::path::PathBuf;

use agentic_core::llm::RamMonitor;
#[cfg(not(target_os = "macos"))]
use agentic_core::llm::parse_meminfo_available_mb;

pub const MEMINFO_PATH: &str = "/proc/meminfo";

#[derive(Debug, Clone)]
pub struct ProcMemInfo {
    #[cfg_attr(target_os = "macos", allow(dead_code))]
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
    #[cfg(target_os = "macos")]
    fn free_mb(&self) -> Option<u64> {
        agentic_core::llm::MeminfoRam.free_mb()
    }

    #[cfg(not(target_os = "macos"))]
    fn free_mb(&self) -> Option<u64> {
        let text = fs::read_to_string(&self.path).ok()?;
        parse_meminfo_available_mb(&text)
    }
}
