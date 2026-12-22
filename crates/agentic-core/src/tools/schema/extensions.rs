use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn extension_tools() -> Vec<Value> {
    let mut tools = vec![tool(
        "describe_image",
        "Read an image file without a vision model: OCR text with {x,y} positions plus an approximate map of colored shapes (color, shape, center, size, text inside) and a coarse layout grid. Coordinates are image pixels. PNG gives the full map; other formats return OCR text only. inspect_visual and screenshot already include this map for the viewport when no vision model is configured.",
        json!({
            "path": { "type": "string" },
            "question": { "type": "string" }
        }),
        &["path"],
    )];
    tools.extend(super::marks::mark_tools());
    tools
}
