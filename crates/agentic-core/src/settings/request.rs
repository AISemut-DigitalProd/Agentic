use serde_json::Value;

use super::agent_settings::AgentSettings;
use crate::llm::{ChatRequest, ModelSpec, SwitchMode, normalize_global_effort};

pub fn chat_request_template(
    settings: &AgentSettings,
    models: Vec<ModelSpec>,
    tools: Vec<Value>,
) -> ChatRequest {
    let (models, priority_count) = priority_first(models, &preferred_model_labels(settings));
    ChatRequest {
        models,
        priority_count,
        mode: SwitchMode::parse(&settings.ai_switch_mode),
        messages: Vec::new(),
        tools,
        auxiliary_label: settings.auxiliary_model.clone(),
        global_effort: normalize_global_effort(&settings.agent_reasoning_effort),
    }
}

pub fn preferred_model_labels(settings: &AgentSettings) -> Vec<String> {
    let orchestrator = &settings.agent_orchestrator_model;
    let lead =
        (settings.orchestration_enabled() && !orchestrator.is_empty()).then_some(orchestrator);
    lead.into_iter()
        .chain(settings.agent_priority.iter())
        .cloned()
        .collect()
}

pub fn cheap_model_first(mut request: ChatRequest) -> ChatRequest {
    let cheap = request.auxiliary_label.trim().to_string();
    if cheap.is_empty() {
        return request;
    }
    let (models, priority_count) = priority_first(std::mem::take(&mut request.models), &[cheap]);
    request.models = models;
    request.priority_count = priority_count;
    request
}

pub fn priority_first(models: Vec<ModelSpec>, priority: &[String]) -> (Vec<ModelSpec>, usize) {
    let (mut first, rest): (Vec<ModelSpec>, Vec<ModelSpec>) = models
        .into_iter()
        .partition(|m| priority.iter().any(|label| m.matches_label(label)));
    first.sort_by_key(|m| priority.iter().position(|label| m.matches_label(label)));
    let count = first.len();
    first.extend(rest);
    (first, count)
}
