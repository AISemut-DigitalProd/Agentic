use serde_json::{Value, json};

use super::builder::tool;
use crate::cli_agents::{ASK_CLI_AGENT_TOOL, CLI_AGENTS};

pub(super) fn cli_agent_tools() -> Vec<Value> {
    vec![tool(
        ASK_CLI_AGENT_TOOL,
        "Ask a local CLI coding agent installed on the user's computer (claude, antigravity, kilo, hermes, codex, opencode) to answer a prompt. It runs on the host outside the sandbox, always needs explicit approval, and may take minutes. Never call these CLIs from execute_python; use this tool.",
        json!({
            "agent": {
                "type": "string",
                "enum": CLI_AGENTS.iter().map(|agent| agent.id).collect::<Vec<_>>()
            },
            "prompt": { "type": "string", "description": "Self-contained task or question for the CLI agent" }
        }),
        &["agent", "prompt"],
    )]
}
