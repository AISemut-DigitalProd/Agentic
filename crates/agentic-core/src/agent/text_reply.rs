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

pub fn apply_text_reply(state: &mut AgentState, content: &str, ui: &dyn AgentUi) -> ReplyEffect {
    state
        .messages
        .push(json!({"role": "assistant", "content": content}));
    state.active_tool_call_id = None;
    let action = match extract_json(content) {
        Some(action) => normalize_final_answer(action),
        None => prose_as_final_answer(content, ui),
    };
    ReplyEffect::ExecuteAction(action)
}

fn prose_as_final_answer(content: &str, ui: &dyn AgentUi) -> Value {
    ui.log(TEXT_REPLY_FINAL_LOG);
    json!({ ACTION_KEY: DONE_ACTION, SUMMARY_KEY: content.trim() })
}
