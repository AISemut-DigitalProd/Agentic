use std::time::Instant;

use serde_json::{Value, json};

use super::empty_reply::apply_empty_reply;
use super::extract_json::extract_json;
use super::model_error::apply_model_error;
use super::ports::AgentUi;
use super::reply_slot::ReplyResult;
use super::state::AgentState;
use super::text_reply::apply_text_reply;
use crate::guard::{is_empty_reply, trim_repetition};
use crate::llm::{ChatReply, ToolCall};
pub use crate::ui_text::REPETITION_TRIMMED_LOG;
use crate::ui_text::{self, MODEL_TEXT_LOG, MODEL_TOOLS_LOG, NARRATION_LOG};

const ASK_USER_TOOL: &str = "ask_user";

#[derive(Debug, Clone, PartialEq)]
pub enum ReplyEffect {
    DispatchQueue,
    ExecuteAction(Value),
    Scheduled,
    Stopped,
    ContextLimit(String),
    ModelGaveUp(String),
    EmptyReplyFallback(Vec<String>),
}

pub fn apply_reply(
    state: &mut AgentState,
    reply: ReplyResult,
    now: Instant,
    ui: &dyn AgentUi,
) -> ReplyEffect {
    state.llm_in_flight = false;
    match reply {
        Ok(reply) => apply_success(state, reply, now, ui),
        Err(error) => apply_model_error(state, &error, now, ui),
    }
}

fn apply_success(
    state: &mut AgentState,
    mut reply: ChatReply,
    now: Instant,
    ui: &dyn AgentUi,
) -> ReplyEffect {
    state.run_input_tokens += reply.input_tokens;
    state.run_output_tokens += reply.output_tokens;
    if is_empty_reply(&reply.content, !reply.tool_calls.is_empty()) {
        return apply_empty_reply(state, vec![reply.model], reply.input_tokens, now, ui);
    }
    state.empty_replies.reset();
    state.model_retries = 0;
    if let Some(trimmed) = trim_repetition(&reply.content) {
        ui.log(REPETITION_TRIMMED_LOG);
        reply.content = trimmed;
    }
    state.preferred_model = Some(reply.model.clone());
    if reply.tool_calls.is_empty() {
        ui.log(&ui_text::render(
            MODEL_TEXT_LOG,
            &[("model", &reply.model), ("content", &reply.content)],
        ));
        return apply_text_reply(state, &reply.content, ui);
    }
    log_narration(&reply.content, ui);
    let names: Vec<&str> = reply.tool_calls.iter().map(|c| c.name.as_str()).collect();
    let names = names.join(", ");
    ui.log(&ui_text::render(
        MODEL_TOOLS_LOG,
        &[("model", &reply.model), ("names", &names)],
    ));
    state.messages.push(assistant_tool_message(&reply));
    state.tool_queue.clear();
    state.tool_queue.extend(reply.tool_calls);
    if let Some(index) = state
        .tool_queue
        .iter()
        .position(|c| c.name == ASK_USER_TOOL)
        && let Some(question) = state.tool_queue.remove(index)
    {
        state.tool_queue.push_front(question);
    }
    ReplyEffect::DispatchQueue
}

fn log_narration(content: &str, ui: &dyn AgentUi) {
    let text = content.trim();
    if text.is_empty() || extract_json(text).is_some() {
        return;
    }
    ui.log(&ui_text::render(NARRATION_LOG, &[("text", text)]));
}

fn assistant_tool_message(reply: &ChatReply) -> Value {
    let content = if reply.content.is_empty() {
        Value::Null
    } else {
        json!(reply.content)
    };
    let calls: Vec<Value> = reply.tool_calls.iter().map(tool_call_json).collect();
    json!({"role": "assistant", "content": content, "tool_calls": calls})
}

fn tool_call_json(call: &ToolCall) -> Value {
    json!({
        "id": call.id,
        "type": "function",
        "function": {"name": call.name, "arguments": call.arguments.to_string()}
    })
}
