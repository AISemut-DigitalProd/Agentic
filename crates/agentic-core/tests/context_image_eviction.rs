use agentic_core::context::hygiene::{
    IMAGE_EVICTION_BATCH, OUTBOUND_IMAGE_BUDGET_BYTES, OUTBOUND_IMAGE_FLOOR, OUTBOUND_IMAGE_LIMIT,
    prune_visual_context,
};
use serde_json::{Value, json};

const SMALL_PAYLOAD: &str = "AAAA";
const DATA_URL_PREFIX: &str = "data:image/jpeg;base64,";
const HINT_STUB_PREFIX: &str = "[Visual snapshot lama dikompres untuk hemat token] ";
const GENERIC_STUB: &str =
    "[Old visual snapshot compressed to save tokens — use the latest DOM and screenshot]";
const BYTE_HEAVY_IMAGES: usize = 13;
const OVERSIZED_IMAGES: usize = 5;

fn image_message(hint: &str, payload: &str) -> Value {
    json!({"role": "user", "content": [
        {"type": "text", "text": hint},
        {"type": "image_url", "image_url": {"url": format!("{DATA_URL_PREFIX}{payload}")}}
    ]})
}

fn conversation(images: usize, payload: &str) -> Vec<Value> {
    let mut messages = vec![json!({"role": "system", "content": "SYS"})];
    for index in 0..images {
        messages.push(image_message(&format!("shot {index}"), payload));
        messages.push(json!({"role": "assistant", "content": format!("saw {index}")}));
    }
    messages
}

fn image_count(messages: &[Value]) -> usize {
    messages
        .iter()
        .filter(|message| message["content"].is_array())
        .count()
}

fn payload_for_bytes(total_bytes: usize, images: usize) -> String {
    "A".repeat(total_bytes / images + 1)
}

#[test]
fn under_threshold_nothing_changes() {
    let mut messages = conversation(OUTBOUND_IMAGE_LIMIT, SMALL_PAYLOAD);
    let before = messages.clone();
    prune_visual_context(&mut messages);
    assert_eq!(messages, before);
}

#[test]
fn over_image_count_evicts_oldest_batch() {
    let mut messages = conversation(OUTBOUND_IMAGE_LIMIT + 1, SMALL_PAYLOAD);
    prune_visual_context(&mut messages);
    assert_eq!(
        image_count(&messages),
        OUTBOUND_IMAGE_LIMIT + 1 - IMAGE_EVICTION_BATCH
    );
    assert_eq!(messages[1]["content"], format!("{HINT_STUB_PREFIX}shot 0"));
    let last_evicted = 1 + 2 * (IMAGE_EVICTION_BATCH - 1);
    assert_eq!(
        messages[last_evicted]["content"],
        format!("{HINT_STUB_PREFIX}shot {}", IMAGE_EVICTION_BATCH - 1)
    );
    assert!(messages[last_evicted + 2]["content"].is_array());
}

#[test]
fn over_byte_budget_evicts_oldest_batch() {
    let payload = payload_for_bytes(OUTBOUND_IMAGE_BUDGET_BYTES, BYTE_HEAVY_IMAGES - 1);
    let mut messages = conversation(BYTE_HEAVY_IMAGES, &payload);
    prune_visual_context(&mut messages);
    assert_eq!(
        image_count(&messages),
        BYTE_HEAVY_IMAGES - IMAGE_EVICTION_BATCH
    );
}

#[test]
fn keeps_minimum_images_even_when_oversized() {
    let payload = payload_for_bytes(OUTBOUND_IMAGE_BUDGET_BYTES, 1);
    let mut messages = conversation(OVERSIZED_IMAGES, &payload);
    prune_visual_context(&mut messages);
    assert_eq!(image_count(&messages), OUTBOUND_IMAGE_FLOOR);
}

#[test]
fn second_pass_is_byte_stable() {
    let mut messages = conversation(OUTBOUND_IMAGE_LIMIT + 1, SMALL_PAYLOAD);
    prune_visual_context(&mut messages);
    let first_pass = serde_json::to_string(&messages).unwrap();
    prune_visual_context(&mut messages);
    assert_eq!(serde_json::to_string(&messages).unwrap(), first_pass);
}

#[test]
fn evicted_prefix_stays_identical_as_new_images_arrive() {
    let mut messages = conversation(OUTBOUND_IMAGE_LIMIT + 1, SMALL_PAYLOAD);
    prune_visual_context(&mut messages);
    let evicted_prefix = serde_json::to_string(&messages[..2 * IMAGE_EVICTION_BATCH]).unwrap();
    messages.push(image_message("shot new", SMALL_PAYLOAD));
    prune_visual_context(&mut messages);
    let after = serde_json::to_string(&messages[..2 * IMAGE_EVICTION_BATCH]).unwrap();
    assert_eq!(after, evicted_prefix);
    assert_eq!(
        image_count(&messages),
        OUTBOUND_IMAGE_LIMIT + 2 - IMAGE_EVICTION_BATCH
    );
}

#[test]
fn eviction_without_text_uses_generic_stub() {
    let bare = json!({"role": "user", "content": [{"type": "image_url", "image_url": {}}]});
    let mut messages = vec![bare; OUTBOUND_IMAGE_LIMIT + 1];
    prune_visual_context(&mut messages);
    assert_eq!(messages[0]["content"], GENERIC_STUB);
}
