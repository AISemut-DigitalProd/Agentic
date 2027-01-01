use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn hermes_parity_tools() -> Vec<Value> {
    vec![
        tool(
            "applescript",
            "Execute macOS AppleScript or JavaScript for Automation (JXA) via osascript. Powers native Apple operational skills (Notes, Reminders, iMessage, Calendar, Mail, Finder, System Events).",
            json!({
                "script": { "type": "string", "description": "AppleScript or JXA source code" },
                "language": { "type": "string", "enum": ["applescript", "javascript"], "description": "Default applescript" },
                "timeout_secs": { "type": "integer", "description": "Timeout in seconds (default 20)" }
            }),
            &["script"],
        ),
        tool(
            "computer_use",
            "Unified macOS computer-use controller combining desktop screenshot/text, CGEvent click/type/key/scroll, app focus, AppleScript, and shell execution for skill-driven automation.",
            json!({
                "action": { "type": "string", "enum": ["snapshot", "click", "double_click", "type", "key", "scroll", "focus_app", "applescript", "shell"] },
                "x": { "type": "integer" },
                "y": { "type": "integer" },
                "text": { "type": "string" },
                "key": { "type": "string" },
                "app": { "type": "string" },
                "script": { "type": "string" },
                "command": { "type": "string" },
                "delta_y": { "type": "integer" }
            }),
            &["action"],
        ),
        tool(
            "memory_fts_search",
            "Full-text BM25 search over MochiAgent SQLite+FTS5 state.db (memories, bot messages, and session transcripts).",
            json!({
                "query": { "type": "string" },
                "limit": { "type": "integer", "description": "Max hits (default 15)" }
            }),
            &["query"],
        ),
        tool(
            "bot_message",
            "Send a message to another Bot Profile on the 24/7 Bot Mode bus or dispatch to a configured messaging channel (Telegram, Discord, Slack, WhatsApp, iMessage, Signal, Matrix, Teams, Email, Webhook).",
            json!({
                "from": { "type": "string", "description": "Sender bot profile id" },
                "to": { "type": "string", "description": "Target bot profile id or channel id" },
                "channel": { "type": "string", "description": "Optional gateway channel id (imessage, telegram, discord, slack, etc.)" },
                "message": { "type": "string" }
            }),
            &["to", "message"],
        ),
    ]
}
