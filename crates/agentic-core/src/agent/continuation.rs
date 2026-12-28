use crate::settings::DEFAULT_MAX_CYCLES;

const UNSET_CYCLE_LIMIT: u32 = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Continuation {
    pub auto_continue: bool,
    pub max_cycles: u32,
}

impl Continuation {
    pub fn cycle_limit(&self) -> u32 {
        if self.max_cycles == UNSET_CYCLE_LIMIT {
            DEFAULT_MAX_CYCLES
        } else {
            self.max_cycles
        }
    }
}

impl Default for Continuation {
    fn default() -> Self {
        Self {
            auto_continue: true,
            max_cycles: DEFAULT_MAX_CYCLES,
        }
    }
}
