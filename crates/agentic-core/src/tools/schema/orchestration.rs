use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn orchestration_tools() -> Vec<Value> {
    vec![
        tool(
            "todo",
            "Manage the task todo list (list, add, done).",
            json!({
                "op": { "type": "string", "enum": ["list", "add", "done"] },
                "text": { "type": "string" },
                "index": { "type": "integer" }
            }),
            &["op"],
        ),
        tool(
            "delegate_task",
            "Run an isolated sub-agent for research, web extraction, file work, or analysis (max 2 concurrent). In orchestration mode, optionally set role (researcher/coder/analyst/reviewer), pass inline context, and pick a worker model.",
            json!({
                "goal": { "type": "string" },
                "role": { "type": "string", "description": "Subtask role: researcher, coder, analyst, reviewer, worker" },
                "context": { "type": "string", "description": "Inline data, notes, or snippet to hand to the worker" },
                "url": { "type": "string" },
                "worker": { "type": "string", "description": "Preferred worker model label (optional)" }
            }),
            &["goal"],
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
