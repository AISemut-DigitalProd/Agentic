mod lenient;

use serde_json::{Value, json};

use super::extract_json::extract_json;
use super::final_answer::normalize_final_answer;
use super::ports::AgentUi;
use super::reply_handler::ReplyEffect;
use super::state::AgentState;
use crate::tools::ACTION_KEY;
use crate::ui_text::TEXT_REPLY_FINAL_LOG;

const DONE_ACTION: &str = "done";
const SUMMARY_KEY: &str = "summary";
const STRUCTURED_REPLY_STARTS: [char; 2] = ['{', '`'];

pub fn apply_text_reply(state: &mut AgentState, content: &str, ui: &dyn AgentUi) -> ReplyEffect {
    state
        .messages
        .push(json!({"role": "assistant", "content": content}));
    state.active_tool_call_id = None;
    let action = match embedded_action(content) {
        Some(action) => action,
        None => prose_as_final_answer(content, ui),
    };
    ReplyEffect::ExecuteAction(action)
}

fn embedded_action(content: &str) -> Option<Value> {
    let action = extract_json(content).map(normalize_final_answer);
    if let Some(action) = action.as_ref().filter(|action| names_an_action(action)) {
        return Some(action.clone());
    }
    if !is_structured_reply(content) {
        return None;
    }
    lenient::recover_final_answer(content).or(action)
}

fn is_structured_reply(content: &str) -> bool {
    content.trim_start().starts_with(STRUCTURED_REPLY_STARTS)
}

fn names_an_action(action: &Value) -> bool {
    action[ACTION_KEY]
        .as_str()
        .is_some_and(|name| !name.trim().is_empty())
}

fn prose_as_final_answer(content: &str, ui: &dyn AgentUi) -> Value {
    ui.log(TEXT_REPLY_FINAL_LOG);
    json!({ ACTION_KEY: DONE_ACTION, SUMMARY_KEY: content.trim() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn braces_inside_prose_are_not_an_action() {
        assert_eq!(
            embedded_action("Async closures: `async || {}` mengembalikan future."),
            None
        );
    }

    #[test]
    fn json_action_inside_text_is_used() {
        let action = embedded_action(r#"Oke {"action":"todo","op":"list"}"#).unwrap();
        assert_eq!(action[ACTION_KEY], "todo");
    }

    #[test]
    fn whole_json_reply_without_action_is_kept() {
        let action = embedded_action(r#"{"status":"NEED_CONTINUATION"}"#).unwrap();
        assert_eq!(action["status"], "NEED_CONTINUATION");
    }

    #[test]
    fn code_braces_in_a_broken_reply_are_not_an_action() {
        let content = "{\"action\": \"done\", \"summary\": \"`println!(\\\"{}\\\")`\"\"}";
        let action = embedded_action(content).unwrap();
        assert_eq!(action[ACTION_KEY], DONE_ACTION);
    }

    #[test]
    fn bare_answer_object_becomes_done() {
        let action = embedded_action(r#"{"answer":"Halo"}"#).unwrap();
        assert_eq!(action[ACTION_KEY], DONE_ACTION);
    }
}
