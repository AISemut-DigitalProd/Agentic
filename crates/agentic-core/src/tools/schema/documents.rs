use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn documents_tools() -> Vec<Value> {
    vec![
        tool(
            "read_document",
            "Read the text and tables of a PDF, DOCX, XLSX or PPTX file inside the allowed folders. Scanned PDFs fall back to OCR when available. Returns plain text.",
            json!({
                "path": { "type": "string", "description": "File path inside the workspace or an allowed folder" }
            }),
            &["path"],
        ),
        tool(
            "generate_image",
            "Generate one or more images from a text prompt with the configured image model and save them as PNG artifacts. This costs money, so the user is asked for approval first.",
            json!({
                "prompt": { "type": "string" },
                "size": { "type": "string", "description": "Optional size such as 1024x1024" },
                "count": { "type": "integer", "description": "Number of images, 1 to 4, default 1" },
                "provider": { "type": "string", "description": "Optional label of the image model to use" }
            }),
            &["prompt"],
        ),
    ]
}
