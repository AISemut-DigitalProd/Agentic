use serde_json::Value;

use super::image_eviction::{ImageCarrier, retire_count};

const IMAGE_PART_TYPE: &str = "image_url";
const IMAGE_URL_KEY: &str = "url";
const HINT_CHARS: usize = 120;
const OLD_VISUAL_STUB: &str =
    "[Old visual snapshot compressed to save tokens — use the latest DOM and screenshot]";

pub fn prune_visual_context(messages: &mut [Value]) {
    let carrier_indices: Vec<usize> = (0..messages.len())
        .rev()
        .filter(|&index| has_image(&messages[index]))
        .collect();
    let carriers: Vec<ImageCarrier> = carrier_indices
        .iter()
        .map(|&index| carrier_of(&messages[index]))
        .collect();
    let retire = retire_count(&carriers);
    for &index in carrier_indices.iter().rev().take(retire) {
        let stub = stub_for(&messages[index]);
        messages[index]["content"] = Value::String(stub);
    }
}

fn image_parts(message: &Value) -> impl Iterator<Item = &Value> {
    message["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|part| part["type"] == IMAGE_PART_TYPE || part.get(IMAGE_PART_TYPE).is_some())
}

fn has_image(message: &Value) -> bool {
    image_parts(message).next().is_some()
}

fn carrier_of(message: &Value) -> ImageCarrier {
    let mut carrier = ImageCarrier {
        blocks: 0,
        bytes: 0,
    };
    for part in image_parts(message) {
        carrier.blocks += 1;
        carrier.bytes += image_bytes(part);
    }
    carrier
}

fn image_bytes(part: &Value) -> usize {
    let image = &part[IMAGE_PART_TYPE];
    image[IMAGE_URL_KEY]
        .as_str()
        .or_else(|| image.as_str())
        .map_or(0, str::len)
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
