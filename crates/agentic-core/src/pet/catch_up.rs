#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatchUp {
    pub steps: u64,
    pub carry: u64,
}

pub fn catch_up(
    last_at: u64,
    now: u64,
    carry: u64,
    interval: u64,
    max_elapsed: u64,
) -> Option<CatchUp> {
    if interval == 0 || now < last_at {
        return None;
    }
    let elapsed = (now - last_at).min(max_elapsed);
    let total = carry.saturating_add(elapsed);
    Some(CatchUp {
        steps: total / interval,
        carry: total % interval,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const INTERVAL: u64 = 600;
    const CAP: u64 = 8 * 3600;

    #[test]
    fn counts_whole_steps_and_keeps_remainder() {
        let result = catch_up(100, 100 + 1500, 0, INTERVAL, CAP).unwrap();
        assert_eq!(
            result,
            CatchUp {
                steps: 2,
                carry: 300
            }
        );
    }

    #[test]
    fn existing_carry_completes_a_step() {
        let result = catch_up(0, 300, 300, INTERVAL, CAP).unwrap();
        assert_eq!(result, CatchUp { steps: 1, carry: 0 });
    }

    #[test]
    fn elapsed_time_is_capped() {
        let result = catch_up(0, 24 * 3600, 0, INTERVAL, CAP).unwrap();
        assert_eq!(result.steps, CAP / INTERVAL);
        assert_eq!(result.carry, 0);
    }

    #[test]
    fn clock_going_backwards_yields_none() {
        assert_eq!(catch_up(500, 100, 0, INTERVAL, CAP), None);
    }

    #[test]
    fn zero_interval_yields_none() {
        assert_eq!(catch_up(0, 100, 0, 0, CAP), None);
    }
}
