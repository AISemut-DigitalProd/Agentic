use std::time::{SystemTime, UNIX_EPOCH};

use super::narrate::Clock;

pub struct SystemClock;

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_millis() as u64)
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_a_plausible_non_decreasing_time() {
        let first = SystemClock.now_ms();
        let second = SystemClock.now_ms();
        assert!(first > 0);
        assert!(second >= first);
    }
}
