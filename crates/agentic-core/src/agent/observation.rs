use serde_json::{Value, json};

use super::state::AgentState;
use crate::context::{spill_tool_result, spillover_dir, turn_chars_used};
use crate::safety::redact_secrets;

const TOOL_CALLS_KEY: &str = "tool_calls";

fn tool_name_for(messages: &[Value], call_id: &str) -> Option<String> {
    messages
        .iter()
        .rev()
        .filter_map(|message| message[TOOL_CALLS_KEY].as_array())
        .flatten()
        .find(|call| call["id"].as_str() == Some(call_id))
        .and_then(|call| call["function"]["name"].as_str())
        .map(str::to_string)
}

pub fn push_observation(state: &mut AgentState, text: impl Into<String>) {
    let hard_stop = state.origin.is_unattended();
    let text = state
        .tool_loop
        .settle(redact_secrets(&text.into()), hard_stop);
    let text = spill_tool_result(
        text,
        &mut state.obs_store,
        spillover_dir(state.run_file.as_deref()).as_deref(),
        turn_chars_used(&state.messages),
    );
    let message = match state.active_tool_call_id.take() {
        Some(id) => {
            let mut message = json!({"role": "tool", "tool_call_id": id, "content": text});
            if let Some(name) = tool_name_for(&state.messages, &id) {
                message["name"] = Value::String(name);
            }
            message
        }
        None => json!({"role": "user", "content": text}),
    };
    state.messages.push(message);
}
