use std::sync::Arc;

use serde_json::{Value, json};

use super::plan_mode::PLAN_MODE_NOTE;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::context::hygiene::near_token_limit;
use crate::prompt::{
    PromptContext, build_runtime_note, build_stable_system_prompt, combined_extra, local_date_time,
};
use crate::scheduler::ClockPort;
use crate::ui_text::NEAR_LIMIT_LOG;

const SYSTEM_ROLE: &str = "system";
const USER_ROLE: &str = "user";
const STEP_LIMIT_MARGIN: u32 = 3;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_clock(mut self, clock: Arc<dyn ClockPort>) -> Self {
        self.clock = clock;
        self
    }

    pub fn runtime_note(&self, near_token_limit: bool) -> String {
        let state = &self.state;
        let current_url = self
            .executor
            .page_view()
            .map(|view| view.url)
            .unwrap_or_default();
        let extra = combined_extra(
            "",
            &state.scratchpad,
            &state.failed_actions,
            state.last_expect.as_deref(),
        );
        let handoff_block = state
            .active_handoff
            .as_ref()
            .map(|handoff| handoff.prompt_block())
            .unwrap_or_default();
        let current_time = local_date_time(self.clock.as_ref());
        build_runtime_note(&PromptContext {
            base_prompt: "",
            current_url: &current_url,
            current_time: &current_time,
            current_step: state.step,
            soft_step_limit: state.max_steps,
            cycle: state.cycle,
            milestones: &state.milestones,
            handoff_block: &handoff_block,
            extra_context: &extra,
            near_token_limit,
        })
    }

    pub(super) fn refresh_system_prompt(&mut self) {
        let mut content =
            build_stable_system_prompt(&self.base_prompt, &self.state.extra_system_context);
        if self.state.plan_mode {
            content = format!("{content}\n\n{PLAN_MODE_NOTE}");
        }
        let system = json!({"role": SYSTEM_ROLE, "content": content});
        match self.state.messages.first_mut() {
            Some(first) if first["role"] == SYSTEM_ROLE => *first = system,
            _ => self.state.messages.insert(0, system),
        }
    }

    pub(super) fn runtime_note_message(&mut self) -> Value {
        let near_limit = near_token_limit(&self.state.messages);
        self.warn_near_limit(near_limit);
        json!({"role": USER_ROLE, "content": self.runtime_note(near_limit)})
    }

    fn warn_near_limit(&mut self, near_token_limit: bool) {
        let max_steps = self.state.max_steps;
        let near_step_limit =
            max_steps > 0 && self.state.step >= max_steps.saturating_sub(STEP_LIMIT_MARGIN);
        if self.continuation.auto_continue
            && !self.state.checkpoint_warned
            && (near_step_limit || near_token_limit)
        {
            self.state.checkpoint_warned = true;
            self.ui.log(NEAR_LIMIT_LOG);
        }
    }
}
