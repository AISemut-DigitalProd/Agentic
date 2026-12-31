use std::time::Instant;

use agentic_core::llm::{
    KeyPoolSet, KeyState, KeyStatus, ModelSpec, PRIMARY_KEY_REFERENCE, mask_key,
};
use agentic_core::settings::{AgentSettings, Secrets};

fn primary_key_status(model: &ModelSpec) -> Option<KeyStatus> {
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

pub fn configured_key_statuses(settings: &AgentSettings, secrets: &Secrets) -> Vec<KeyStatus> {
    let pooled = KeyPoolSet::for_models(&settings.agent_key_pool, secrets, &settings.models)
        .quota_view(Instant::now());
    let mut keys: Vec<KeyStatus> = settings
        .models
        .iter()
        .filter(|model| !pooled.contains_key(model.display_label()))
        .filter_map(primary_key_status)
        .collect();
    keys.extend(pooled.into_values().flatten());
    keys
}
