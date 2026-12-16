use std::time::Instant;

use serde_json::{Value, json};

use super::model_error::apply_model_error;
use super::ports::AgentUi;
use super::reply_slot::ReplyResult;
use super::state::AgentState;
use super::text_reply::apply_text_reply;
use crate::llm::{ChatReply, ToolCall};

const ASK_USER_TOOL: &str = "ask_user";

#[derive(Debug, Clone, PartialEq)]
pub enum ReplyEffect {
    DispatchQueue,
    ExecuteAction(Value),
    Scheduled,
    Stopped,
    ContextLimit(String),
    ModelGaveUp(String),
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
    reply: ChatReply,
    now: Instant,
    ui: &dyn AgentUi,
) -> ReplyEffect {
    state.run_input_tokens += reply.input_tokens;
    state.run_output_tokens += reply.output_tokens;
    state.model_retries = 0;
    state.preferred_model = Some(reply.model.clone());
    if reply.tool_calls.is_empty() {
        ui.log(&format!("🤖 {}: {}", reply.model, reply.content));
        return apply_text_reply(state, &reply.content, now, ui);
    }
    let names: Vec<&str> = reply.tool_calls.iter().map(|c| c.name.as_str()).collect();
    ui.log(&format!("🤖 {} [tools]: {}", reply.model, names.join(", ")));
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
