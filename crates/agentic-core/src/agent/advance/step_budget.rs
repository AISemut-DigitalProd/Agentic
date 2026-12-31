use serde_json::{Value, json};

const NO_STEP_LIMIT: u32 = 0;
const WRAP_UP_PERCENT: u32 = 80;
const PERCENT_BASE: u32 = 100;
const USER_ROLE: &str = "user";
const WRAP_UP_NOTICE: &str = "=== STEP BUDGET NOTICE (NOT A USER MESSAGE) ===\nThe step budget is nearly used up. Stop new discovery and verification now. Finish with the deliverable using what you already have and say plainly what is still missing, or call need_continuation if substantial work remains.";
const FINAL_NOTICE: &str = "=== STEP BUDGET NOTICE (NOT A USER MESSAGE) ===\nThis is your last call. Do not use any tools. Reply in plain text with the best answer you can give from what you have, and say what is left undone.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepPhase {
    Normal,
    WrapUp,
    Final,
}

pub fn wrap_up_step(limit: u32) -> u32 {
    limit.saturating_mul(WRAP_UP_PERCENT) / PERCENT_BASE
}

pub fn step_phase(step: u32, limit: u32) -> StepPhase {
    if limit == NO_STEP_LIMIT {
        return StepPhase::Normal;
    }
    if step > limit {
        return StepPhase::Final;
    }
    if step >= wrap_up_step(limit) {
        return StepPhase::WrapUp;
    }
    StepPhase::Normal
}

pub fn final_step(step: u32, limit: u32) -> bool {
    step_phase(step, limit) == StepPhase::Final
}

pub fn grace_spent(step: u32, limit: u32) -> bool {
    limit > NO_STEP_LIMIT && step > limit
}

pub fn step_notice(phase: StepPhase) -> Option<Value> {
    let text = match phase {
        StepPhase::Normal => return None,
        StepPhase::WrapUp => WRAP_UP_NOTICE,
        StepPhase::Final => FINAL_NOTICE,
    };
    Some(json!({"role": USER_ROLE, "content": text}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phases_follow_the_budget() {
        assert_eq!(step_phase(71, 90), StepPhase::Normal);
        assert_eq!(step_phase(72, 90), StepPhase::WrapUp);
        assert_eq!(step_phase(90, 90), StepPhase::WrapUp);
        assert_eq!(step_phase(91, 90), StepPhase::Final);
        assert_eq!(step_phase(500, NO_STEP_LIMIT), StepPhase::Normal);
        assert!(final_step(91, 90));
        assert!(!final_step(90, 90));
    }

    #[test]
    fn grace_is_spent_only_after_the_limit() {
        assert!(!grace_spent(90, 90));
        assert!(grace_spent(91, 90));
        assert!(!grace_spent(91, NO_STEP_LIMIT));
    }

    #[test]
    fn normal_phase_has_no_notice() {
        assert!(step_notice(StepPhase::Normal).is_none());
        assert!(step_notice(StepPhase::Final).is_some());
    }
}
