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
            "Generate a real image (photo, painting, illustration, poster art) from a short English prompt of 15 to 30 words (first the subject and exactly what it is doing, then the setting, lighting and art style; no extra sentences about faces or feelings, because long prompts make the model drop the action) and save it as an artifact shown in chat. Uses the image model tagged \"image\" in Settings, or free built-in services when none is tagged (AI Horde SDXL first, which can take 1 to 4 minutes in its queue, then Pollinations; one image per call). The app asks the user for approval itself, so call it directly and never ask_user for permission first. If it fails, draw a detailed SVG illustration with render_html instead.",
            json!({
                "prompt": { "type": "string" },
                "size": { "type": "string", "description": "Optional size such as 1024x1024" },
                "count": { "type": "integer", "description": "Number of images, 1 to 4, default 1; the free service makes one" },
                "provider": { "type": "string", "description": "Optional label of the image model to use" }
            }),
            &["prompt"],
        ),
    ]
}
