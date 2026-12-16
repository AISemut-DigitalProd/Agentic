#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StagnationVerdict {
    Ok,
    SwitchStrategy,
    PauseForUser,
}

const SWITCH_STREAK: u32 = 2;
const FIRST_ATTEMPT: u32 = 1;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct StagnationGuard {
    last_action: String,
    last_fingerprint: String,
    stagnant_streak: u32,
}

impl StagnationGuard {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn observe(&mut self, action_sig: &str, fingerprint: &str) -> StagnationVerdict {
        let repeated = !self.last_action.is_empty()
            && action_sig == self.last_action
            && (fingerprint.is_empty() || fingerprint == self.last_fingerprint);
        if repeated {
            self.stagnant_streak += 1;
        } else {
            self.last_action = action_sig.to_string();
            self.last_fingerprint = fingerprint.to_string();
            self.stagnant_streak = FIRST_ATTEMPT;
        }
        match self.stagnant_streak {
            streak if streak < SWITCH_STREAK => StagnationVerdict::Ok,
            SWITCH_STREAK => StagnationVerdict::SwitchStrategy,
            _ => StagnationVerdict::PauseForUser,
        }
    }
}
