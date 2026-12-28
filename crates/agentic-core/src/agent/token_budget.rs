use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::status::set_status;
use crate::ui_text::{self, TOKEN_BUDGET_LOG, TOKEN_BUDGET_STATUS};

const NO_TOKEN_BUDGET: u64 = 0;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn run_tokens_used(&self) -> u64 {
        self.state.run_input_tokens + self.state.run_output_tokens
    }

    pub(super) fn token_budget_spent(&self) -> bool {
        self.token_budget > NO_TOKEN_BUDGET && self.run_tokens_used() >= self.token_budget
    }

    pub(super) fn pause_for_token_budget(&mut self) {
        self.state.running = false;
        self.state.paused = true;
        self.state.pending_at = None;
        let used = self.run_tokens_used().to_string();
        let limit = self.token_budget.to_string();
        self.ui.log(&ui_text::render(
            TOKEN_BUDGET_LOG,
            &[("used", &used), ("limit", &limit)],
        ));
        set_status(&mut self.state, &self.ui, TOKEN_BUDGET_STATUS);
        self.save_run(false);
    }
}
