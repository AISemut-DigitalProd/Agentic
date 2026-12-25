use std::time::Instant;

use serde_json::json;

use super::extract_json::extract_json;
use super::final_answer::normalize_final_answer;
use super::ports::AgentUi;
use super::reply_handler::ReplyEffect;
use super::state::AgentState;
use crate::ui_text::{TEXT_REPLY_RETRY_LOG, TEXT_REPLY_STOP_LOG};

pub const MAX_JSON_RETRIES: u32 = 2;
pub const NOT_JSON_NUDGE: &str = "Your last reply was not valid JSON. Send ONLY one JSON object.";

pub fn apply_text_reply(
    state: &mut AgentState,
    content: &str,
    now: Instant,
    ui: &dyn AgentUi,
) -> ReplyEffect {
    let Some(action) = extract_json(content) else {
        return nudge_for_json(state, now, ui);
    };
    state.json_retries = 0;
    state
        .messages
        .push(json!({"role": "assistant", "content": content}));
    state.active_tool_call_id = None;
    ReplyEffect::ExecuteAction(normalize_final_answer(action))
}

fn nudge_for_json(state: &mut AgentState, now: Instant, ui: &dyn AgentUi) -> ReplyEffect {
    state.json_retries += 1;
    if state.json_retries > MAX_JSON_RETRIES {
        ui.log(TEXT_REPLY_STOP_LOG);
        state.running = false;
        return ReplyEffect::Stopped;
    }
    ui.log(TEXT_REPLY_RETRY_LOG);
    state
        .messages
        .push(json!({"role": "user", "content": NOT_JSON_NUDGE}));
    state.pending_at = Some(now);
    ReplyEffect::Scheduled
}
