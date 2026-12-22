use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn mark_tools() -> Vec<Value> {
    vec![
        tool(
            "click_mark",
            "Click a numbered mark from the latest interactive marks list. Pass the snapshot id shown with the list.",
            json!({
                "mark": { "type": "integer" },
                "snapshot": { "type": "integer" }
            }),
            &["mark"],
        ),
        tool(
            "type_mark",
            "Type text into a numbered mark from the latest interactive marks list. Pass the snapshot id shown with the list.",
            json!({
                "mark": { "type": "integer" },
                "snapshot": { "type": "integer" },
                "text": { "type": "string" }
            }),
            &["mark", "text"],
        ),
        tool(
            "hover_mark",
            "Hover over a numbered mark from the latest interactive marks list. Pass the snapshot id shown with the list.",
            json!({
                "mark": { "type": "integer" },
                "snapshot": { "type": "integer" }
            }),
            &["mark"],
        ),
    ]
}
