use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn orchestration_tools() -> Vec<Value> {
    vec![
        tool(
            "todo",
            "Manage the task todo list (list, add, done, write). write replaces the whole list (or merges by id when merge is true) and returns the list with a revision number; the active list is restored after context compression.",
            json!({
                "op": { "type": "string", "enum": ["list", "add", "done", "write"] },
                "text": { "type": "string" },
                "index": { "type": "integer" },
                "todos": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "id": { "type": "string" },
                            "content": { "type": "string" },
                            "status": { "type": "string", "enum": ["pending", "in_progress", "completed", "cancelled"] },
                            "parent": { "type": "string" }
                        },
                        "required": ["id", "content", "status"]
                    }
                },
                "merge": { "type": "boolean", "description": "With write: update items by id instead of replacing the list." }
            }),
            &["op"],
        ),
        tool(
            "delegate_task",
            "Run an isolated sub-agent for research, web extraction, file work, or analysis (max 2 concurrent). In orchestration mode, optionally set role (researcher/coder/analyst/reviewer), pass inline context, and pick a worker model. Set background to true to get a handle immediately and keep working; then pass poll or cancel with that handle instead of a goal.",
            json!({
                "goal": { "type": "string" },
                "role": { "type": "string", "description": "Subtask role: researcher, coder, analyst, reviewer, worker" },
                "context": { "type": "string", "description": "Inline data, notes, or snippet to hand to the worker" },
                "url": { "type": "string" },
                "worker": { "type": "string", "description": "Preferred worker model label (optional)" },
                "background": { "type": "boolean", "description": "Start the sub-agent in the background and return a handle at once." },
                "poll": { "type": "string", "description": "Handle of a background sub-agent whose status or report to fetch." },
                "cancel": { "type": "string", "description": "Handle of a background sub-agent to stop." }
            }),
            &[],
        ),
        tool(
            "schedule",
            "Manage recurring scheduled agent jobs (add, list, remove).",
            json!({
                "op": { "type": "string", "enum": ["add", "list", "remove"] },
                "expr": { "type": "string", "description": "e.g. every:30m, every:2h, daily:09:00" },
                "prompt": { "type": "string" },
                "id": { "type": "string" }
            }),
            &["op"],
        ),
    ]
}
