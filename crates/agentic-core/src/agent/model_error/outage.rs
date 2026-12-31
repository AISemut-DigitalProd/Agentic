use std::time::Duration;

use super::failure_class::FailureClass;

pub const MAX_MODEL_RETRIES: u32 = 3;
pub const MAX_OUTAGE_RETRIES: u32 = 6;
pub const MAX_RUN_MODEL_RETRIES: u32 = 40;
pub const OUTAGE_WINDOW: Duration = Duration::from_secs(20 * 60);

pub fn is_outage(class: FailureClass) -> bool {
    matches!(class, FailureClass::Overloaded | FailureClass::RateLimit)
}

pub fn streak_limit(class: FailureClass) -> u32 {
    if is_outage(class) {
        MAX_OUTAGE_RETRIES
    } else {
        MAX_MODEL_RETRIES
    }
}

pub fn within_budget(
    class: FailureClass,
    streak: u32,
    run_total: u32,
    waited: Duration,
    next_wait: Duration,
) -> bool {
    if run_total > MAX_RUN_MODEL_RETRIES || streak > streak_limit(class) {
        return false;
    }
    !is_outage(class) || waited + next_wait <= OUTAGE_WINDOW
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHORT_WAIT: Duration = Duration::from_secs(10);

    #[test]
    fn outages_get_a_longer_streak_than_other_errors() {
        assert!(within_budget(
            FailureClass::Overloaded,
            6,
            6,
            Duration::ZERO,
            SHORT_WAIT
        ));
        assert!(!within_budget(
            FailureClass::Overloaded,
            7,
            7,
            Duration::ZERO,
            SHORT_WAIT
        ));
        assert!(within_budget(
            FailureClass::Other,
            3,
            3,
            Duration::ZERO,
            SHORT_WAIT
        ));
        assert!(!within_budget(
            FailureClass::Other,
            4,
            4,
            Duration::ZERO,
            SHORT_WAIT
        ));
    }

    #[test]
    fn the_outage_window_is_bounded() {
        let near_end = OUTAGE_WINDOW - SHORT_WAIT;
        assert!(within_budget(
            FailureClass::RateLimit,
            1,
            1,
            near_end,
            SHORT_WAIT
        ));
        assert!(!within_budget(
            FailureClass::RateLimit,
            1,
            1,
            near_end,
            SHORT_WAIT * 2
        ));
    }

    #[test]
    fn the_run_total_caps_every_class() {
        let total = MAX_RUN_MODEL_RETRIES + 1;
        assert!(!within_budget(
            FailureClass::Overloaded,
            1,
            total,
            Duration::ZERO,
            SHORT_WAIT
        ));
        assert!(!within_budget(
            FailureClass::Other,
            1,
            total,
            Duration::ZERO,
            SHORT_WAIT
        ));
    }
}
