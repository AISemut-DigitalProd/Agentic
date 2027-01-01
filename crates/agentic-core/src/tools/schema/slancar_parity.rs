use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn parity_tools() -> Vec<Value> {
    vec![
        tool(
            "self_improve",
            "Inspect, record, vote on, or prune learned harness lessons for continuous self-improvement.",
            json!({
                "op": { "type": "string", "enum": ["status", "lessons", "reflect", "upvote", "downvote", "prune_lesson", "needs_review"] },
                "id": { "type": "string" },
                "lesson": { "type": "string" },
                "scope": { "type": "string" },
                "kind": { "type": "string" },
                "keywords": { "type": "array", "items": { "type": "string" } }
            }),
            &["op"],
        ),
        tool(
            "terminal",
            "Run a sandboxed shell command inside the workspace (Seatbelt on macOS, bubblewrap/Docker on Linux).",
            json!({
                "command": { "type": "string" },
                "timeout_secs": { "type": "integer" }
            }),
            &["command"],
        ),
        tool(
            "process_manage",
            "Start, list, inspect logs, or stop sandboxed background processes in the workspace.",
            json!({
                "op": { "type": "string", "enum": ["start", "list", "logs", "stop"] },
                "id": { "type": "string" },
                "command": { "type": "string" }
            }),
            &["op"],
        ),
        tool(
            "fill_form",
            "Fill multiple form inputs in a single action to save steps and tokens.",
            json!({
                "fields": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "ref": { "type": "string" },
                            "selector": { "type": "string" },
                            "value": { "type": "string" }
                        }
                    }
                },
                "submit": { "type": "boolean" }
            }),
            &["fields"],
        ),
        tool(
            "draw",
            "Draw smooth pointer strokes on a canvas or whiteboard element.",
            json!({
                "selector": { "type": "string" },
                "strokes": {
                    "type": "array",
                    "items": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": { "x": { "type": "number" }, "y": { "type": "number" } }
                        }
                    }
                },
                "points": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": { "x": { "type": "number" }, "y": { "type": "number" } }
                    }
                }
            }),
            &[],
        ),
        tool(
            "vision_analyze",
            "Capture and visually analyze the current viewport to answer a question.",
            json!({
                "question": { "type": "string" },
                "selector": { "type": "string" }
            }),
            &["question"],
        ),
        tool(
            "editor_open",
            "Open a file at an optional line and column in the configured code editor (VS Code, Cursor, Antigravity, Zed, or macOS default).",
            json!({
                "path": { "type": "string" },
                "line": { "type": "integer" },
                "col": { "type": "integer" },
                "editor": { "type": "string" }
            }),
            &["path"],
        ),
        tool(
            "editor_context",
            "Read numbered source code lines around a target line in a workspace or project file.",
            json!({
                "path": { "type": "string" },
                "line": { "type": "integer" },
                "radius": { "type": "integer" }
            }),
            &["path"],
        ),
        tool(
            "editor_patch",
            "Apply a targeted exact search-and-replace edit to a workspace file.",
            json!({
                "path": { "type": "string" },
                "target": { "type": "string" },
                "replacement": { "type": "string" }
            }),
            &["path", "target", "replacement"],
        ),
    ]
}
