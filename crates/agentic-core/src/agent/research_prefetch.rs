use serde_json::Value;

use super::builtin::builtin_name;
use super::denied_repeat::action_key;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::source_fallback::RESEARCH_TOOLS;
use crate::approval::refuse_credential_entry;
use crate::shell_hooks::HookEvent;
use crate::tool_registry::{Admission, ToolRegistry};
use crate::tools::tool_call_to_action;

pub const MIN_PREFETCH_BATCH: usize = 2;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn prefetch_research_batch(&self) {
        if self.safeguards.parental.is_some() {
            return;
        }
        let actions: Vec<Value> = self
            .research_head()
            .into_iter()
            .filter(|action| self.can_prefetch(action))
            .collect();
        if actions.len() >= MIN_PREFETCH_BATCH {
            self.executor.prefetch(&actions);
        }
    }

    fn research_head(&self) -> Vec<Value> {
        self.state
            .tool_queue
            .iter()
            .take_while(|call| RESEARCH_TOOLS.contains(&call.name.as_str()))
            .map(|call| tool_call_to_action(&call.name, &call.arguments))
            .collect()
    }

    fn can_prefetch(&self, action: &Value) -> bool {
        let name = builtin_name(action);
        RESEARCH_TOOLS.contains(&name)
            && !self.hooked(name)
            && self.consent_request(name, action).is_none()
            && !self.state.denied_actions.contains(&action_key(action))
            && refuse_credential_entry(name, action).is_none()
            && matches!(
                ToolRegistry::builtin().admit(name, action),
                Admission::Ready { consent: None, .. }
            )
    }

    fn hooked(&self, name: &str) -> bool {
        self.safeguards.hooks.as_ref().is_some_and(|setup| {
            setup.hooks.has_hook_for(HookEvent::PreToolCall, name)
                || setup.hooks.unapproved_for(name).is_some()
        })
    }
}
