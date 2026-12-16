use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn capture_tools() -> Vec<Value> {
    vec![
        tool(
            "inspect_visual",
            "Capture the current viewport and send it to the vision model for validation (layout, animation/canvas output, text overlap, coding previews). Saves a JPEG evidence file.",
            json!({
                "question": { "type": "string" }
            }),
            &[],
        ),
        tool(
            "screenshot",
            "Capture a PNG screenshot of the current viewport as evidence; when a vision model is configured the image is also attached for visual validation of coding/animation/UI results.",
            json!({
                "question": { "type": "string" }
            }),
            &[],
        ),
    ]
}

pub(super) fn recall_tools() -> Vec<Value> {
    vec![tool(
        "recall_observation",
        "Retrieve the full stored page context for an earlier observation ID (e.g. obs#3).",
        json!({
            "id": { "type": "string" }
        }),
        &["id"],
    )]
}
