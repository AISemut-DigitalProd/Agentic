use agentic_core::llm::{KeyState, KeyStatus, ModelSpec, PRIMARY_KEY_REFERENCE, mask_key};

pub fn primary_key_status(model: &ModelSpec) -> Option<KeyStatus> {
    if model.api_key.is_empty() {
        return None;
    }
    Some(KeyStatus {
        reference: PRIMARY_KEY_REFERENCE.to_string(),
        masked: mask_key(&model.api_key),
        state: KeyState::Ready,
        retry_in: None,
        quota: None,
        uses: 0,
    })
}
