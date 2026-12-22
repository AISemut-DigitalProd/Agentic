use crate::settings::UNLIMITED_CYCLES;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Continuation {
    pub auto_continue: bool,
    pub max_cycles: u32,
}

impl Default for Continuation {
    fn default() -> Self {
        Self {
            auto_continue: true,
            max_cycles: UNLIMITED_CYCLES,
        }
    }
}
