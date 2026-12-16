use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn mcp_tools() -> Vec<Value> {
    vec![
        tool(
            "list_mcp",
            "List configured MCP servers and their status.",
            json!({}),
            &[],
        ),
        tool(
            "mcp_tools",
            "List tools exposed by an MCP server.",
            json!({
                "server": { "type": "string" }
            }),
            &["server"],
        ),
        tool(
            "mcp",
            "Call a tool on a connected MCP server.",
            json!({
                "server": { "type": "string" },
                "tool": { "type": "string" },
                "arguments": { "type": "object" }
            }),
            &["server", "tool"],
        ),
        tool(
            "mcp_resource",
            "Read a resource URI from an MCP server.",
            json!({
                "server": { "type": "string" },
                "uri": { "type": "string" }
            }),
            &["server", "uri"],
        ),
        tool(
            "mcp_prompt",
            "Get a prompt from an MCP server.",
            json!({
                "server": { "type": "string" },
                "prompt": { "type": "string" },
                "arguments": { "type": "object" }
            }),
            &["server", "prompt"],
        ),
        tool(
            "install_mcp",
            "Install a stdio or HTTP MCP server.",
            json!({
                "name": { "type": "string" },
                "command": { "type": "string" },
                "args": { "type": "array", "items": { "type": "string" } },
                "url": { "type": "string" }
            }),
            &["name"],
        ),
        tool(
            "remove_mcp",
            "Remove a configured MCP server.",
            json!({
                "name": { "type": "string" }
            }),
            &["name"],
        ),
        tool(
            "webmcp",
            "Call a WebMCP tool registered by the current website.",
            json!({
                "tool": { "type": "string" },
                "arguments": { "type": "object" }
            }),
            &["tool"],
        ),
    ]
}
