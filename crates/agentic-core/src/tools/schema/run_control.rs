use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn run_control_tools() -> Vec<Value> {
    vec![
        tool(
            "need_continuation",
            "Request automatic handoff to a fresh job when near step/context limits.",
            json!({
                "current_url": { "type": "string" },
                "completed_milestones": { "type": "array", "items": { "type": "string" } },
                "current_state_summary": { "type": "string" },
                "next_exact_action": { "type": "string" },
                "remaining_milestones": { "type": "array", "items": { "type": "string" } }
            }),
            &["current_state_summary", "next_exact_action"],
        ),
        tool(
            "ask_user",
            "Pause and show a question in chat when user input is required for an important decision. Ask users to sign in themselves; never ask for passwords.",
            json!({
                "question": { "type": "string" },
                "choices": { "type": "array", "items": { "type": "string" }, "maxItems": 5, "description": "Distinct meaningful choices. Omit for an open-ended question." }
            }),
            &["question"],
        ),
        tool(
            "done",
            "Finish the task and present the final summary to the user.",
            json!({
                "summary": { "type": "string" }
            }),
            &["summary"],
        ),
    ]
}
