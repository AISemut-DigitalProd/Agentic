use serde_json::{Value, json};

use super::client::ChatRequest;

pub const ACTION_CATALOG_PROMPT: &str = include_str!("../../assets/prompts/action_catalog.md");

const SYSTEM_ROLE: &str = "system";
const CATALOG_GAP: &str = "\n\n";

pub fn text_mode_request(request: &ChatRequest, sent_tools: bool) -> Option<ChatRequest> {
    if sent_tools || request.tools.is_empty() {
        return None;
    }
    Some(with_action_catalog(request))
}

fn with_action_catalog(request: &ChatRequest) -> ChatRequest {
    let mut messages = request.messages.clone();
    match messages.iter_mut().find(|message| is_text_system(message)) {
        Some(system) => append_catalog(system),
        None => messages.insert(
            0,
            json!({"role": SYSTEM_ROLE, "content": ACTION_CATALOG_PROMPT}),
        ),
    }
    ChatRequest {
        messages,
        ..request.clone()
    }
}

fn is_text_system(message: &Value) -> bool {
    message["role"] == SYSTEM_ROLE && message["content"].is_string()
}

fn append_catalog(system: &mut Value) {
    let content = system["content"].as_str().unwrap_or_default();
    system["content"] = json!(format!("{content}{CATALOG_GAP}{ACTION_CATALOG_PROMPT}"));
}
