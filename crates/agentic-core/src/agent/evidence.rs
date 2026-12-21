use std::time::Instant;

use serde_json::{Value, json};

use super::observation_event::Observation;
use super::observation_store::ObservationStore;

pub const NO_VISION_MESSAGE: &str = "inspect_visual is unavailable because no vision-capable model is configured. Use screen_text for OCR/desktop text, or ask the user to add a model and pick it under Settings → AI → Vision / auxiliary model, then retry.";
pub const SCREENSHOT_FAILED: &str = "Screenshot failed; continue with DOM/canvas coordinates.";
pub const VISUAL_FAILED: &str = "Visual snapshot failed; continue with DOM/canvas coordinates.";
pub const RECALL_CHARS: usize = 6000;

pub fn screenshot_observation(path: &str, png_base64: Option<String>) -> Observation {
    let now = Instant::now();
    let Some(data) = png_base64 else {
        let text = format!(
            "Screenshot saved to {path} (no vision model configured; inspect via DOM/OCR or configure a vision model to validate visually)."
        );
        return Observation::new(text, now).verified(true);
    };
    let text = format!(
        "Screenshot PNG saved to {path}. Validate the result visually: make sure elements/animation/text render correctly, are not clipped/overlapping, and match the task criteria. If there are defects, explain the corrective action."
    );
    Observation::new(text, now)
        .with_attachment(image_part("image/png", &data))
        .verified(true)
}

pub fn visual_observation(path: &str, jpeg_base64: &str, question: &str) -> Observation {
    let question = question.trim();
    let text = if question.is_empty() {
        format!(
            "Current viewport visual snapshot (use viewport {{x,y}} coordinates for click_xy/dblclick/drag on the canvas). File: {path}. Validate the real rendering: layout, readable/non-overlapping text, animation/canvas elements visible as expected."
        )
    } else {
        format!(
            "Current viewport visual snapshot. File: {path}. Validation question: {question}. Answer from what is visible and name {{x,y}} coordinates if click_xy is needed."
        )
    };
    Observation::new(text, Instant::now())
        .with_attachment(image_part("image/jpeg", jpeg_base64))
        .verified(true)
}

pub fn recall_observation(store: &ObservationStore, id: &str) -> String {
    let body = store
        .get(id)
        .map(|text| text.chars().take(RECALL_CHARS).collect::<String>())
        .unwrap_or_else(|| format!("Observation '{id}' not found."));
    format!("[{id}] {body}")
}

fn image_part(mime: &str, data: &str) -> Value {
    json!({"type": "image_url", "image_url": {"url": format!("data:{mime};base64,{data}")}})
}
