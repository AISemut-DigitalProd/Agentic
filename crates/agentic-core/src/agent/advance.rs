use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;

const STEP_LIMIT_STATUS: &str = "Paused (step limit)";
const STEP_LIMIT_LOG: &str = "⏸ Step soft limit reached — click Resume to continue.";
const UNLIMITED_STEPS: &str = "∞";
const NO_STEP_LIMIT: u32 = 0;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn advance(&mut self) {
        let limit = self.state.max_steps;
        if limit > NO_STEP_LIMIT && self.state.step >= limit {
            self.pause_for_step_limit();
            return;
        }
        self.state.step += 1;
        self.state.pending_at = None;
        let total = if limit == NO_STEP_LIMIT {
            UNLIMITED_STEPS.to_string()
        } else {
            limit.to_string()
        };
        self.ui.status(&format!("Step {}/{total}", self.state.step));
        self.state.llm_in_flight = true;
        self.llm
            .start(self.state.messages.clone(), self.state.reply.clone());
    }

    fn pause_for_step_limit(&mut self) {
        self.state.running = false;
        self.state.paused = true;
        self.state.pending_at = None;
        self.ui.log(STEP_LIMIT_LOG);
        self.ui.status(STEP_LIMIT_STATUS);
    }
}
