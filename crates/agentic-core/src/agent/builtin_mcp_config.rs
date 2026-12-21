use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::mcp::{InstallRequest, McpConfig};
use crate::ui_text;

pub const MCP_UNAVAILABLE: &str = "MCP is not configured.";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_mcp_config(mut self, config: McpConfig) -> Self {
        self.mcp_config = Some(config);
        self
    }

    pub(super) fn install_mcp(&mut self, action: &Value) -> ActionOutcome {
        let request = InstallRequest::from_action(action);
        let result = match self.mcp_config.as_ref() {
            Some(config) => config.install(&request),
            None => Err(MCP_UNAVAILABLE.to_string()),
        };
        let name = &request.name;
        let observation = match result {
            Ok(saved) => {
                self.ui.log(&ui_text::render(
                    ui_text::MCP_INSTALLED_LOG,
                    &[("saved", &saved)],
                ));
                format!(
                    "MCP server '{saved}' installed to mcp.json and enabled. You can now call its tools via the \"mcp\" action."
                )
            }
            Err(error) => {
                self.ui.log(&ui_text::render(
                    ui_text::MCP_INSTALL_FAILED_LOG,
                    &[("name", name), ("error", &error)],
                ));
                format!("Failed to install MCP '{name}': {error}")
            }
        };
        ActionOutcome::Continue { observation }
    }

    pub(super) fn remove_mcp(&mut self, action: &Value) -> ActionOutcome {
        let name = action["name"].as_str().unwrap_or_default();
        let result = match self.mcp_config.as_ref() {
            Some(config) => config.remove(name),
            None => Err(MCP_UNAVAILABLE.to_string()),
        };
        let observation = match result {
            Ok(()) => {
                self.ui.log(&ui_text::render(
                    ui_text::MCP_DELETED_LOG,
                    &[("name", name)],
                ));
                format!("MCP server '{name}' removed.")
            }
            Err(error) => {
                self.ui.log(&ui_text::render(
                    ui_text::MCP_DELETE_FAILED_LOG,
                    &[("name", name), ("error", &error)],
                ));
                format!("Failed to delete MCP '{name}': {error}")
            }
        };
        ActionOutcome::Continue { observation }
    }
}
