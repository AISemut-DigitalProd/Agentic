use serde_json::Value;

use super::model_spec::ModelSpec;

pub const MIN_CONTEXT_TOKENS: u32 = 8_000;
pub const CHARS_PER_TOKEN: u32 = 4;

const VISION_MARKERS: [&str; 2] = ["image_url", "data:image"];

pub fn messages_need_vision(messages: &[Value]) -> bool {
    let joined = serde_json::to_string(messages).unwrap_or_default();
    VISION_MARKERS.iter().any(|marker| joined.contains(marker))
}

pub fn route_models(
    models: &[ModelSpec],
    messages: &[Value],
    auxiliary_label: &str,
) -> Vec<ModelSpec> {
    let joined_len = serde_json::to_string(messages).unwrap_or_default().len();
    let estimated = u32::try_from(joined_len).unwrap_or(u32::MAX) / CHARS_PER_TOKEN;
    let needed = estimated.max(MIN_CONTEXT_TOKENS);
    let needs_vision = messages_need_vision(messages);
    let auxiliary = auxiliary_label.trim();
    let mut routed = models.to_vec();
    routed.sort_by_key(|model| {
        let aux_first = needs_vision && model.matches_label(auxiliary);
        let vision_ok = !needs_vision || model.effective_vision();
        let context_ok = model.effective_context() >= needed;
        (!aux_first, !vision_ok, !context_ok)
    });
    routed
}
