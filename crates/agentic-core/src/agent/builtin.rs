use std::time::Instant;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::evidence::recall_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::tools::{ACTION_KEY, TOOL_SEARCH};
use crate::ui_text;

const NEED_CONTINUATION: &str = "need_continuation";
const STATUS_KEY: &str = "status";

pub fn builtin_name(action: &Value) -> &str {
    let continuation = action[STATUS_KEY]
        .as_str()
        .is_some_and(|status| status.eq_ignore_ascii_case(NEED_CONTINUATION));
    if continuation {
        NEED_CONTINUATION
    } else {
        action[ACTION_KEY].as_str().unwrap_or_default()
    }
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn try_builtin(&mut self, action: &Value, now: Instant) -> Option<ActionOutcome> {
        let outcome = match builtin_name(action) {
            "plan" => self.plan(action),
            "milestone_update" => self.milestone_update(action),
            "todo" => self.todo(action),
            "note" => self.note(action),
            "ask_user" => self.ask_user(action),
            "done" => self.done(action),
            NEED_CONTINUATION => self.need_continuation(action, now),
            "wait_for" => self.wait_for(action),
            "recall_observation" => self.recall(action),
            "remember" => self.remember(action),
            "memory" => self.memory_op(action),
            "memory_search" => self.memory_search(action),
            "session_search" => self.session_search(action),
            "list_skills" => self.list_skills(),
            "search_skills" => self.search_skills(action),
            "use_skill" => self.use_skill(action),
            "create_skill" => self.create_skill(action),
            "delete_skill" => self.delete_skill(action),
            "draft_skill" => self.draft_skill(action),
            "commit_skill" => self.commit_skill(),
            "learn_skill" => self.learn_skill(action),
            "evolve_skill" => self.evolve_skill(action),
            "patch_skill" => self.patch_skill(action),
            "skill_stats" => self.skill_stats(),
            "install_mcp" => self.install_mcp(action),
            "remove_mcp" => self.remove_mcp(action),
            "list_mcp" => self.list_mcp(),
            "mcp_tools" => self.mcp_tools(action),
            "mcp" => self.mcp_call(action),
            "mcp_resource" => self.mcp_resource(action),
            "mcp_prompt" => self.mcp_prompt(action),
            TOOL_SEARCH => self.tool_search(action),
            _ => return self.try_extra_builtin(action),
        };
        Some(outcome)
    }

    fn recall(&mut self, action: &Value) -> ActionOutcome {
        let id = action["id"].as_str().unwrap_or_default();
        self.ui
            .log(&ui_text::render(ui_text::RECALL_LOG, &[("id", id)]));
        ActionOutcome::Continue {
            observation: recall_observation(&self.state.obs_store, id),
        }
    }
}
