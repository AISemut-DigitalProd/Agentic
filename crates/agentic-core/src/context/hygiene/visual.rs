use serde_json::Value;

const IMAGE_PART_TYPE: &str = "image_url";
const HINT_CHARS: usize = 120;
const OLD_VISUAL_STUB: &str =
    "[Old visual snapshot compressed to save tokens — use the latest DOM and screenshot]";

pub fn prune_visual_context(messages: &mut [Value], max_screenshots: usize) {
    let mut kept = 0usize;
    for message in messages.iter_mut().rev() {
        if !has_image(message) {
            continue;
        }
        if kept < max_screenshots {
            kept += 1;
            continue;
        }
        message["content"] = Value::String(stub_for(message));
    }
}

fn has_image(message: &Value) -> bool {
    message["content"].as_array().is_some_and(|parts| {
        parts
            .iter()
            .any(|part| part["type"] == IMAGE_PART_TYPE || part.get(IMAGE_PART_TYPE).is_some())
    })
}

fn stub_for(message: &Value) -> String {
    let hint = message["content"]
        .as_array()
        .and_then(|parts| parts.iter().find_map(|part| part["text"].as_str()))
        .unwrap_or_default();
    if hint.is_empty() {
        return OLD_VISUAL_STUB.to_string();
    }
    format!(
        "[Visual snapshot lama dikompres untuk hemat token] {}",
        hint.chars().take(HINT_CHARS).collect::<String>()
    )
}
