use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn memory_tools() -> Vec<Value> {
    vec![
        tool(
            "memory_search",
            "Search stored agent memories and page history.",
            json!({
                "query": { "type": "string" }
            }),
            &["query"],
        ),
        tool(
            "remember",
            "Save an important fact or preference into persistent memory.",
            json!({
                "text": { "type": "string" }
            }),
            &["text"],
        ),
        tool(
            "memory",
            "Manage curated persistent memory in USER.md (profile/preferences) or MEMORY.md (facts/lessons).",
            json!({
                "op": { "type": "string", "enum": ["add", "replace", "remove", "list"] },
                "target": { "type": "string", "enum": ["memory", "user"] },
                "text": { "type": "string" },
                "old_text": { "type": "string" }
            }),
            &["op"],
        ),
        tool(
            "session_search",
            "Full-text search past agent sessions and conversations (SQLite FTS5).",
            json!({
                "query": { "type": "string" },
                "limit": { "type": "integer" }
            }),
            &["query"],
        ),
    ]
}
