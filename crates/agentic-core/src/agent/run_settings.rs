use serde_json::{Value, json};

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::{AgentRuntime, Continuation};
use crate::approval::Approvals;
use crate::settings::AgentSettings;

const IMAGE_ONLY_TASK: &str = "Describe this image.";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_context_compress(mut self, enabled: bool) -> Self {
        self.context_compress = enabled;
        self
    }

    pub fn with_approvals(mut self, approvals: Approvals) -> Self {
        self.approvals = approvals;
        self
    }

    pub fn approvals_mut(&mut self) -> &mut Approvals {
        &mut self.approvals
    }

    pub fn apply_settings(&mut self, settings: &AgentSettings) {
        self.state.max_steps = settings.agent_max_steps;
        self.token_budget = settings.agent_max_run_tokens;
        self.approvals.auto_allow = settings.agent_auto_allow;
        self.context_compress = settings.agent_context_compress;
        self.safeguards.apply_settings(settings);
        self.continuation = Continuation {
            auto_continue: settings.agent_auto_continue,
            max_cycles: settings.agent_max_cycles,
        };
    }

    pub fn attach_image(&mut self, image: &str) {
        self.attached_image = Some(image.to_string()).filter(|image| !image.is_empty());
    }

    pub fn has_attached_image(&self) -> bool {
        self.attached_image.is_some()
    }

    pub(super) fn task_message(&mut self, task: &str) -> Value {
        let Some(image) = self.attached_image.take() else {
            return json!({"role": "user", "content": task});
        };
        let text = if task.is_empty() {
            IMAGE_ONLY_TASK
        } else {
            task
        };
        json!({"role": "user", "content": [
            {"type": "text", "text": text},
            {"type": "image_url", "image_url": {"url": image}},
        ]})
    }
}
