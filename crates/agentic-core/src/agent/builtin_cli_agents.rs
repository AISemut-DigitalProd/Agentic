use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::cli_agents::{CliAgentRunner, CliNotice, meta};
use crate::ui_text;

pub const CLI_AGENTS_UNAVAILABLE: &str = "CLI agents are not configured.";
const AGENT_KEY: &str = "agent";
const PROMPT_KEY: &str = "prompt";
pub const CLI_AGENT_NEEDS_PROMPT: &str = "ask_cli_agent needs a non-empty prompt.";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_cli_agents(mut self, runner: CliAgentRunner) -> Self {
        self.cli_agents = Some(runner);
        self
    }

    pub(super) fn ask_cli_agent(&mut self, action: &Value) -> ActionOutcome {
        let id = action[AGENT_KEY].as_str().unwrap_or_default().trim();
        let prompt = action[PROMPT_KEY].as_str().unwrap_or_default().trim();
        let Some(agent) = meta(id) else {
            return continue_with(format!("Unknown CLI agent: {id}"));
        };
        if prompt.is_empty() {
            return continue_with(CLI_AGENT_NEEDS_PROMPT.into());
        }
        let Some(runner) = self.cli_agents.as_ref() else {
            return continue_with(CLI_AGENTS_UNAVAILABLE.into());
        };
        self.ui.log(&ui_text::render(
            ui_text::CLI_AGENT_LOG,
            &[("agent", agent.label), ("prompt", prompt)],
        ));
        runner.spawn(agent.id.to_string(), prompt.to_string());
        ActionOutcome::Async
    }

    pub(super) fn accept_cli_notice(&mut self, notice: CliNotice) {
        self.ui.log(&notice.line);
        if notice.toast {
            self.ui.stream_notice(&notice.line);
        }
    }
}

fn continue_with(observation: String) -> ActionOutcome {
    ActionOutcome::Continue { observation }
}
