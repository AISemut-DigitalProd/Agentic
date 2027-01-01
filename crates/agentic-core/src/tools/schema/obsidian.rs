use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn obsidian_tools() -> Vec<Value> {
    vec![
        tool(
            "obsidian_search",
            "Search cross-agent shared memories, skills, and notes inside the user's Obsidian Vault.",
            json!({
                "query": { "type": "string" },
                "limit": { "type": "integer" }
            }),
            &["query"],
        ),
        tool(
            "obsidian_read_note",
            "Read a Markdown note from the user's Obsidian Vault by vault-relative path.",
            json!({
                "path": { "type": "string" }
            }),
            &["path"],
        ),
        tool(
            "obsidian_remember",
            "Save a verified cross-agent memory note into Obsidian Shared Memories (secrets are automatically redacted).",
            json!({
                "title": { "type": "string" },
                "content": { "type": "string" },
                "project": { "type": "string" },
                "tags": { "type": "array", "items": { "type": "string" } }
            }),
            &["title", "content"],
        ),
        tool(
            "obsidian_sync",
            "Sync MochiAgent memories, skills, and MCP registry across agents in Obsidian Vault or inspect graph stats.",
            json!({
                "op": { "type": "string", "enum": ["sync", "graph_stats"] }
            }),
            &["op"],
        ),
    ]
}
