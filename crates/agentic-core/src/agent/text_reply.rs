mod lenient;

use serde_json::{Value, json};

use super::extract_json::extract_json;
use super::final_answer::normalize_final_answer;
use super::reply_handler::ReplyEffect;
use super::state::AgentState;
use crate::tools::ACTION_KEY;

const DONE_ACTION: &str = "done";
const SUMMARY_KEY: &str = "summary";
const STRUCTURED_REPLY_STARTS: [char; 2] = ['{', '`'];

pub fn apply_text_reply(state: &mut AgentState, content: &str) -> ReplyEffect {
    state.active_tool_call_id = None;
    let embedded = embedded_action(content);
    let stored = embedded
        .as_ref()
        .map_or(content, |action| stored_content(action, content));
    state
        .messages
        .push(json!({"role": "assistant", "content": stored}));
    let action = embedded.unwrap_or_else(|| prose_as_final_answer(content));
    ReplyEffect::ExecuteAction(action)
}

fn stored_content<'a>(action: &'a Value, content: &'a str) -> &'a str {
    if action[ACTION_KEY] != DONE_ACTION {
        return content;
    }
    action[SUMMARY_KEY].as_str().unwrap_or(content)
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

fn prose_as_final_answer(content: &str) -> Value {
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

    fn state_after(content: &str) -> (AgentState, ReplyEffect) {
        let mut state = AgentState::default();
        let effect = apply_text_reply(&mut state, content);
        (state, effect)
    }

    fn last_assistant_text(state: &AgentState) -> String {
        state.messages.last().unwrap()["content"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn done_summary(effect: &ReplyEffect) -> String {
        match effect {
            ReplyEffect::ExecuteAction(action) => {
                assert_eq!(action[ACTION_KEY], DONE_ACTION);
                action[SUMMARY_KEY].as_str().unwrap().to_string()
            }
            other => panic!("unexpected effect {other:?}"),
        }
    }

    #[test]
    fn bare_summary_json_is_final_answer_without_extra_keys() {
        let reply =
            r#"{"summary": "17 x 23 = 391.", "question": "lagi?", "language": "Indonesian"}"#;
        let (state, effect) = state_after(reply);
        assert_eq!(done_summary(&effect), "17 x 23 = 391.");
        assert_eq!(last_assistant_text(&state), "17 x 23 = 391.");
    }

    #[test]
    fn fenced_summary_json_is_final_answer() {
        let reply = "```json\n{\"summary\": \"391\", \"language\": \"id\"}\n```";
        let (state, effect) = state_after(reply);
        assert_eq!(done_summary(&effect), "391");
        assert_eq!(last_assistant_text(&state), "391");
    }

    #[test]
    fn prose_reply_stays_unchanged() {
        let (state, effect) = state_after("Hasilnya 391.");
        assert_eq!(done_summary(&effect), "Hasilnya 391.");
        assert_eq!(last_assistant_text(&state), "Hasilnya 391.");
    }

    #[test]
    fn tool_call_json_still_dispatches_and_keeps_raw_text() {
        let reply = r#"{"action":"todo","op":"list"}"#;
        let (state, effect) = state_after(reply);
        match effect {
            ReplyEffect::ExecuteAction(action) => assert_eq!(action[ACTION_KEY], "todo"),
            other => panic!("unexpected effect {other:?}"),
        }
        assert_eq!(last_assistant_text(&state), reply);
    }
}
