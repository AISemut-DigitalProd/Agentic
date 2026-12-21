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
            "Search past agent sessions with a local SQLite FTS5 index (no LLM). Modes: query searches (one hit per continued-session lineage, [id #n] marks the message); session_id reads a session (head and tail); session_id with around_message scrolls a window of messages around #n; no arguments browses recent sessions.",
            json!({
                "query": { "type": "string" },
                "session_id": { "type": "string" },
                "around_message": { "type": "integer" },
                "window": { "type": "integer" },
                "limit": { "type": "integer" }
            }),
            &[],
        ),
    ]
}
