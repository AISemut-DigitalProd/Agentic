use std::sync::atomic::{AtomicU64, Ordering};

const AVAILABLE_KEY: &str = "MemAvailable:";
const KIB_PER_MIB: u64 = 1024;
#[cfg(not(target_os = "macos"))]
const MEMINFO_PATH: &str = "/proc/meminfo";
const UNKNOWN: u64 = u64::MAX;

pub trait RamMonitor: Send + Sync {
    fn free_mb(&self) -> Option<u64>;
}

pub fn parse_meminfo_available_mb(meminfo: &str) -> Option<u64> {
    let line = meminfo
        .lines()
        .find(|line| line.starts_with(AVAILABLE_KEY))?;
    let kib: u64 = line
        .trim_start_matches(AVAILABLE_KEY)
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    Some(kib / KIB_PER_MIB)
}

#[derive(Debug)]
pub struct FixedRam(AtomicU64);

impl FixedRam {
    pub fn new(free_mb: u64) -> Self {
        Self(AtomicU64::new(free_mb))
    }

    pub fn unknown() -> Self {
        Self(AtomicU64::new(UNKNOWN))
    }

    pub fn set(&self, free_mb: u64) {
        self.0.store(free_mb, Ordering::Relaxed);
    }
}

impl RamMonitor for FixedRam {
    fn free_mb(&self) -> Option<u64> {
        match self.0.load(Ordering::Relaxed) {
            UNKNOWN => None,
            value => Some(value),
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct MeminfoRam;

impl RamMonitor for MeminfoRam {
    #[cfg(target_os = "macos")]
    fn free_mb(&self) -> Option<u64> {
        macos_available_mb()
    }

    #[cfg(not(target_os = "macos"))]
    fn free_mb(&self) -> Option<u64> {
        let meminfo = std::fs::read_to_string(MEMINFO_PATH).ok()?;
        parse_meminfo_available_mb(&meminfo)
    }
}

#[cfg(target_os = "macos")]
fn macos_available_mb() -> Option<u64> {
    let output = std::process::Command::new("vm_stat").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    parse_vm_stat_available_mb(&text)
}

#[cfg(target_os = "macos")]
pub fn parse_vm_stat_available_mb(text: &str) -> Option<u64> {
    let mut page_size: u64 = 4096;
    let mut available_pages: u64 = 0;
    let mut found = false;
    for line in text.lines() {
        if let Some(rest) = line.split("page size of ").nth(1)
            && let Some(num) = rest.split_whitespace().next()
            && let Ok(parsed) = num.parse::<u64>()
        {
            page_size = parsed;
            continue;
        }
        let is_reclaimable = line.starts_with("Pages free:")
            || line.starts_with("Pages inactive:")
            || line.starts_with("Pages speculative:");
        if is_reclaimable
            && let Some(val) = line.split(':').nth(1)
            && let Ok(pages) = val.trim().trim_end_matches('.').parse::<u64>()
        {
            available_pages = available_pages.saturating_add(pages);
            found = true;
        }
    }
    found.then(|| (available_pages.saturating_mul(page_size)) / (1024 * 1024))
}
