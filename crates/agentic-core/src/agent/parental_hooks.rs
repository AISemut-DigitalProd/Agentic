use std::time::Instant;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn parental_refuses(&mut self, name: &str, action: &Value, now: Instant) -> bool {
        let Some(observation) = self.parental_refusal(name, action) else {
            return false;
        };
        self.apply_outcome(ActionOutcome::Continue { observation }, now);
        true
    }

    pub(super) fn parental_refusal(&self, name: &str, action: &Value) -> Option<String> {
        let service = self.safeguards.parental.clone()?;
        service.check_tool(name, action).err().or_else(|| {
            let (request, _) = self.consent_request(name, action)?;
            service.gate_request(&request)
        })
    }

    pub(super) fn parental_refuses_prompt(&mut self, text: &str) -> bool {
        let Some(service) = self.safeguards.parental.clone() else {
            return false;
        };
        let Err(message) = service.check_prompt(text) else {
            return false;
        };
        self.ui.log(&message);
        true
    }

    pub(super) fn parental_context(&self, extra_context: &str) -> String {
        let prompt = self
            .safeguards
            .parental
            .as_ref()
            .and_then(|service| service.child_system_prompt());
        match prompt {
            Some(prompt) => format!("{prompt}\n\n{extra_context}"),
            None => extra_context.to_string(),
        }
    }
}
