use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn multi_agent_tools() -> Vec<Value> {
    vec![
        tool(
            "parallel_subagents",
            "Run 2 to 4 specialized subagents concurrently (RAM-safe semaphore) and collect all outputs. Ideal for fanning out independent research, audits, or coding subtasks.",
            json!({
                "tasks": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "role": { "type": "string", "description": "researcher, coder, reviewer, tester, analyst" },
                            "goal": { "type": "string" },
                            "context": { "type": "string" },
                            "model": { "type": "string", "description": "Optional preferred model label" }
                        },
                        "required": ["goal"]
                    }
                },
                "max_concurrency": { "type": "integer", "description": "1 to 4 concurrent workers (default 3)" }
            }),
            &["tasks"],
        ),
        tool(
            "run_workflow",
            "Execute a multi-phase DAG workflow (parallel fan-out or sequential pipeline with {{step_id}} and {{prev}} variable substitution) plus optional final aggregation.",
            json!({
                "name": { "type": "string" },
                "phases": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "name": { "type": "string" },
                            "mode": { "type": "string", "enum": ["parallel", "sequence"] },
                            "tasks": {
                                "type": "array",
                                "items": {
                                    "type": "object",
                                    "properties": {
                                        "id": { "type": "string" },
                                        "role": { "type": "string" },
                                        "prompt": { "type": "string" },
                                        "model": { "type": "string" }
                                    },
                                    "required": ["id", "prompt"]
                                }
                            }
                        },
                        "required": ["name", "tasks"]
                    }
                },
                "aggregate_prompt": { "type": "string", "description": "Optional final synthesis prompt" },
                "max_concurrency": { "type": "integer" }
            }),
            &["name", "phases"],
        ),
        tool(
            "swarm",
            "Coordinate a multi-agent Swarm on a shared message board. Actions: title, add, post (wakes @mentioned workers), status, kill, clear.",
            json!({
                "action": { "type": "string", "enum": ["title", "add", "post", "status", "kill", "clear"] },
                "title": { "type": "string" },
                "name": { "type": "string" },
                "role": { "type": "string" },
                "model": { "type": "string" },
                "brief": { "type": "string" },
                "message": { "type": "string", "description": "Message to post on the board; @mention workers to wake them" }
            }),
            &["action"],
        ),
    ]
}
