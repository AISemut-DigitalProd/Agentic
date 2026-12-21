use std::time::Instant;

use serde_json::json;

use super::completion::ActionOutcome;
use super::mcp_runner::McpOutcome;
use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
pub use crate::ui_text::OAUTH_WAIT_STATUS;
use crate::ui_text::{self, MCP_OAUTH_FAILED_LOG, MCP_OAUTH_OPEN_LOG};

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn accept_mcp(&mut self, outcome: McpOutcome, now: Instant) {
        match outcome {
            McpOutcome::Done { log, observation } => {
                if self.state.running || self.state.awaiting_completion {
                    self.ui.log(&log);
                }
                self.accept_completion(observation, now);
            }
            McpOutcome::OAuth { server, auth_url } => {
                if !self.state.running && !self.state.awaiting_completion {
                    return;
                }
                self.state.awaiting_completion = false;
                match auth_url {
                    Ok(url) => self.open_oauth_page(&server, &url, now),
                    Err(error) => self.oauth_failed(&server, &error, now),
                }
            }
        }
    }

    fn open_oauth_page(&mut self, server: &str, url: &str, now: Instant) {
        self.ui
            .log(&ui_text::render(MCP_OAUTH_OPEN_LOG, &[("server", server)]));
        self.executor
            .execute(&json!({"action": "open_tab", "url": url}));
        let observation = format!(
            "The OAuth page for MCP server '{server}' is open. After the user signs in and clicks Resume, retry the MCP call for '{server}'."
        );
        let status = OAUTH_WAIT_STATUS.to_string();
        self.apply_outcome(
            ActionOutcome::Pause {
                observation,
                status,
            },
            now,
        );
    }

    fn oauth_failed(&mut self, server: &str, error: &str, now: Instant) {
        self.ui.log(&ui_text::render(
            MCP_OAUTH_FAILED_LOG,
            &[("server", server), ("error", error)],
        ));
        push_observation(
            &mut self.state,
            format!("MCP '{server}' requires OAuth but failed to start the OAuth flow: {error}"),
        );
        self.state.pending_at = Some(now);
    }
}
