use serde_json::{Value, json};

use crate::tools::ACTION_KEY;

const DONE_ACTION: &str = "done";
const SUMMARY_KEY: &str = "summary";
const ANSWER_KEYS: [&str; 6] = [
    "answer",
    "final_answer",
    "response",
    "reply",
    "message",
    SUMMARY_KEY,
];

pub fn normalize_final_answer(action: Value) -> Value {
    if action.get(ACTION_KEY).is_some() {
        return action;
    }
    match answer_text(&action) {
        Some(text) => json!({ ACTION_KEY: DONE_ACTION, SUMMARY_KEY: text }),
        None => action,
    }
}

fn answer_text(action: &Value) -> Option<&str> {
    ANSWER_KEYS
        .iter()
        .find_map(|key| action.get(key)?.as_str())
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_answer_becomes_done() {
        let normalized = normalize_final_answer(json!({ "answer": "Saya AISemut." }));
        assert_eq!(
            normalized,
            json!({ "action": "done", "summary": "Saya AISemut." })
        );
    }

    #[test]
    fn real_action_is_untouched() {
        let action = json!({ "action": "note", "fact": "x" });
        assert_eq!(normalize_final_answer(action.clone()), action);
    }

    #[test]
    fn object_without_answer_is_untouched() {
        let action = json!({ "foo": "bar" });
        assert_eq!(normalize_final_answer(action.clone()), action);
    }

    #[test]
    fn blank_answer_is_untouched() {
        let action = json!({ "answer": "  " });
        assert_eq!(normalize_final_answer(action.clone()), action);
    }
}
