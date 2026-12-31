use serde_json::Value;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::tool_registry::{ToolRegistry, mcp_server_label};

const MCP_CALL: &str = "mcp";
const SERVER_KEY: &str = "server";
const TOOL_KEY: &str = "tool";
const ARGUMENTS_KEY: &str = "arguments";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn repaired_arguments(&self, name: &str, arguments: &Value) -> Value {
        let mut repaired = ToolRegistry::builtin().repair(name, arguments);
        if name == MCP_CALL {
            self.repair_mcp_arguments(&mut repaired);
        }
        repaired
    }

    fn repair_mcp_arguments(&self, call: &mut Value) {
        let label = mcp_server_label(
            call[SERVER_KEY].as_str().unwrap_or_default().trim(),
            call[TOOL_KEY].as_str().unwrap_or_default().trim(),
        );
        let Some(nested) = call.get(ARGUMENTS_KEY) else {
            return;
        };
        call[ARGUMENTS_KEY] = self.live_tools.repair(&label, nested);
    }
}
