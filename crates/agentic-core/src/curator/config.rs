const SECS_PER_HOUR: u64 = 3600;
const SECS_PER_DAY: u64 = 24 * SECS_PER_HOUR;
const DEFAULT_INTERVAL_DAYS: u64 = 7;
const DEFAULT_MIN_IDLE_HOURS: u64 = 2;
const DEFAULT_STALE_AFTER_DAYS: u64 = 14;
const DEFAULT_ARCHIVE_AFTER_DAYS: u64 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CuratorConfig {
    pub enabled: bool,
    pub interval_secs: u64,
    pub min_idle_secs: u64,
    pub stale_after_secs: u64,
    pub archive_after_secs: u64,
}

impl Default for CuratorConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_secs: DEFAULT_INTERVAL_DAYS * SECS_PER_DAY,
            min_idle_secs: DEFAULT_MIN_IDLE_HOURS * SECS_PER_HOUR,
            stale_after_secs: DEFAULT_STALE_AFTER_DAYS * SECS_PER_DAY,
            archive_after_secs: DEFAULT_ARCHIVE_AFTER_DAYS * SECS_PER_DAY,
        }
    }
}
