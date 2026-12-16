use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::status::set_status;

const STEP_LIMIT_STATUS: &str = "Paused (step limit)";
const STEP_LIMIT_LOG: &str = "⏸ Step soft limit reached — click Resume to continue.";
const STOPPED_STATUS: &str = "Stopped";
const UNLIMITED_STEPS: &str = "∞";
const NO_STEP_LIMIT: u32 = 0;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn advance(&mut self) {
        if self.state.collecting > 0 {
            return;
        }
        let limit = self.state.max_steps;
        if limit > NO_STEP_LIMIT && self.state.step >= limit {
            self.pause_for_step_limit();
            return;
        }
        if let Err(reason) = self.llm.ready() {
            self.stop_unready(&reason);
            return;
        }
        self.state.step += 1;
        self.state.pending_at = None;
        let total = if limit == NO_STEP_LIMIT {
            UNLIMITED_STEPS.to_string()
        } else {
            limit.to_string()
        };
        let step = self.state.step;
        set_status(&mut self.state, &self.ui, &format!("Step {step}/{total}"));
        self.llm.begin_step(step);
        self.ui
            .stream_notice(&format!("Step {step} — Inspecting page & planning…"));
        self.state.llm_in_flight = true;
        self.llm
            .start(self.state.messages.clone(), self.state.reply.clone());
    }

    fn stop_unready(&mut self, reason: &str) {
        self.state.running = false;
        self.state.pending_at = None;
        self.ui.log(reason);
        set_status(&mut self.state, &self.ui, STOPPED_STATUS);
    }

    fn pause_for_step_limit(&mut self) {
        self.state.running = false;
        self.state.paused = true;
        self.state.pending_at = None;
        self.ui.log(STEP_LIMIT_LOG);
        set_status(&mut self.state, &self.ui, STEP_LIMIT_STATUS);
    }
}
