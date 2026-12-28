use std::sync::atomic::{AtomicU64, Ordering};

const AVAILABLE_KEY: &str = "MemAvailable:";
const KIB_PER_MIB: u64 = 1024;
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
    fn free_mb(&self) -> Option<u64> {
        let meminfo = std::fs::read_to_string(MEMINFO_PATH).ok()?;
        parse_meminfo_available_mb(&meminfo)
    }
}
