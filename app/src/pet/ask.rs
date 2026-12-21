use serde_json::{Value, json};
use tauri::{AppHandle, command};

use crate::agent_host::ops::agent_op;

const AGENT_CHAT_OP: &str = "agentChat";

fn chat_payload(text: &str) -> Option<Value> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(json!({ "op": AGENT_CHAT_OP, "text": trimmed }))
}

#[command]
pub fn pet_ask(app: AppHandle, text: String) {
    if let Some(payload) = chat_payload(&text) {
        agent_op(app, payload);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_blank_text() {
        assert!(chat_payload("").is_none());
        assert!(chat_payload("  \n\t ").is_none());
    }

    #[test]
    fn trims_text_into_agent_chat_payload() {
        let payload = chat_payload("  hello  ").unwrap();
        assert_eq!(payload["op"], AGENT_CHAT_OP);
        assert_eq!(payload["text"], "hello");
    }
}
