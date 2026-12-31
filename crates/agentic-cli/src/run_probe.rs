use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

const MILLIS_PER_SECOND: f64 = 1000.0;

#[derive(Debug, Default)]
pub struct RunProbe {
    retries: AtomicU32,
    waited_millis: AtomicU64,
    cancelled: AtomicBool,
}

impl RunProbe {
    pub fn record(&self, retries: u32, waited: Duration) {
        let millis = u64::try_from(waited.as_millis()).unwrap_or(u64::MAX);
        self.retries.store(retries, Ordering::Relaxed);
        self.waited_millis.store(millis, Ordering::Relaxed);
    }

    pub fn retries(&self) -> u32 {
        self.retries.load(Ordering::Relaxed)
    }

    pub fn waited_secs(&self) -> f64 {
        self.waited_millis.load(Ordering::Relaxed) as f64 / MILLIS_PER_SECOND
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_retries_and_wait() {
        let probe = RunProbe::default();
        probe.record(3, Duration::from_millis(4500));
        assert_eq!(probe.retries(), 3);
        assert_eq!(probe.waited_secs(), 4.5);
    }

    #[test]
    fn cancel_is_sticky() {
        let probe = RunProbe::default();
        assert!(!probe.is_cancelled());
        probe.cancel();
        assert!(probe.is_cancelled());
    }
}
