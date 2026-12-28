use std::time::Instant;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::ui_text;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RunOrigin {
    #[default]
    Interactive,
    Scheduled,
    Gateway,
}

impl RunOrigin {
    pub fn is_unattended(self) -> bool {
        matches!(self, Self::Scheduled | Self::Gateway)
    }
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn start_as(&mut self, origin: RunOrigin, extra_context: &str, task: &str, now: Instant) {
        if origin.is_unattended() && self.background_paused(ui_text::ESTOP_BACKGROUND_COMPONENT) {
            return;
        }
        self.start(extra_context, task, now);
        self.state.origin = origin;
    }
}
