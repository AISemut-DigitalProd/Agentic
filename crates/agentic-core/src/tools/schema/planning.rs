use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn plan_tools() -> Vec<Value> {
    vec![
        tool(
            "plan",
            "Create a step-by-step milestone plan for multi-step tasks.",
            json!({
                "milestones": { "type": "array", "items": { "type": "string" } },
                "success": { "type": "string" }
            }),
            &["milestones"],
        ),
        tool(
            "milestone_update",
            "Update status of a milestone in the current plan.",
            json!({
                "index": { "type": "integer" },
                "status": { "type": "string", "enum": ["pending", "in_progress", "done", "failed"] },
                "note": { "type": "string" }
            }),
            &["index", "status"],
        ),
    ]
}
