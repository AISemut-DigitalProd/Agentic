use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::tools::{agent_tools, find_tools, tool_name};
use crate::ui_text;

const NO_MATCH: &str = "tool_search: no tool matched. Use select:name or other keywords.";
const LOADED_HEADER: &str = "tool_search loaded these tools; call them by name:";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn tool_search(&mut self, action: &Value) -> ActionOutcome {
        let query = action["query"].as_str().unwrap_or_default();
        let matches = find_tools(&agent_tools(), query);
        self.ui.log(&ui_text::render(
            ui_text::TOOL_SEARCH_LOG,
            &[("query", query), ("count", &matches.len().to_string())],
        ));
        if matches.is_empty() {
            return ActionOutcome::Continue {
                observation: NO_MATCH.to_string(),
            };
        }
        let schemas: Vec<String> = matches
            .iter()
            .map(|tool| tool["function"].to_string())
            .collect();
        for tool in &matches {
            self.state.loaded_tools.insert(tool_name(tool).to_string());
        }
        ActionOutcome::Continue {
            observation: format!("{LOADED_HEADER}\n{}", schemas.join("\n")),
        }
    }
}
