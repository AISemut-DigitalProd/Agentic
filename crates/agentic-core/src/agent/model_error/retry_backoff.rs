use std::time::Duration;

const BASE_SECS: f64 = 2.0;
const CAP_SECS: f64 = 60.0;
const MAX_JITTER_RATIO: f64 = 0.5;
const RANDOM_BYTES: usize = 4;

pub fn jittered_backoff(attempt: u32) -> Duration {
    backoff_with_jitter(attempt, random_unit())
}

pub fn backoff_with_jitter(attempt: u32, jitter_unit: f64) -> Duration {
    let exponent = attempt.saturating_sub(1).min(i32::MAX as u32) as i32;
    let base = (BASE_SECS * 2f64.powi(exponent)).min(CAP_SECS);
    let jitter = base * MAX_JITTER_RATIO * jitter_unit.clamp(0.0, 1.0);
    Duration::from_secs_f64((base + jitter).min(CAP_SECS))
}

fn random_unit() -> f64 {
    let mut bytes = [0u8; RANDOM_BYTES];
    if getrandom::fill(&mut bytes).is_err() {
        return 0.0;
    }
    f64::from(u32::from_le_bytes(bytes)) / f64::from(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_exponentially_from_two_seconds() {
        assert_eq!(backoff_with_jitter(1, 0.0), Duration::from_secs(2));
        assert_eq!(backoff_with_jitter(2, 0.0), Duration::from_secs(4));
        assert_eq!(backoff_with_jitter(3, 0.0), Duration::from_secs(8));
    }

    #[test]
    fn jitter_adds_up_to_half_and_the_cap_holds() {
        assert_eq!(backoff_with_jitter(1, 1.0), Duration::from_secs(3));
        assert_eq!(backoff_with_jitter(10, 1.0), Duration::from_secs(60));
    }

    #[test]
    fn random_backoff_stays_in_range() {
        let wait = jittered_backoff(2);
        assert!(wait >= Duration::from_secs(4) && wait <= Duration::from_secs(6));
    }
}
