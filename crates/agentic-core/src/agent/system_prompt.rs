use serde_json::json;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::context::hygiene::near_token_limit;
use crate::prompt::{PromptContext, build_agent_system_prompt, combined_extra};

const SYSTEM_ROLE: &str = "system";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn dynamic_system_prompt(&self, near_token_limit: bool) -> String {
        let state = &self.state;
        let current_url = self
            .executor
            .page_view()
            .map(|view| view.url)
            .unwrap_or_default();
        let extra = combined_extra(
            &state.extra_system_context,
            &state.scratchpad,
            &state.failed_actions,
            state.last_expect.as_deref(),
        );
        let handoff_block = state
            .active_handoff
            .as_ref()
            .map(|handoff| handoff.prompt_block())
            .unwrap_or_default();
        build_agent_system_prompt(&PromptContext {
            base_prompt: &self.base_prompt,
            current_url: &current_url,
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
        let near_limit = near_token_limit(&self.state.messages);
        let content = self.dynamic_system_prompt(near_limit);
        let system = json!({"role": SYSTEM_ROLE, "content": content});
        match self.state.messages.first_mut() {
            Some(first) if first["role"] == SYSTEM_ROLE => *first = system,
            _ => self.state.messages.insert(0, system),
        }
    }
}
