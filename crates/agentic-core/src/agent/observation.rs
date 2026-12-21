use serde_json::json;

use super::state::AgentState;

pub fn push_observation(state: &mut AgentState, text: impl Into<String>) {
    let hard_stop = state.origin.is_unattended();
    let text = state.tool_loop.settle(text.into(), hard_stop);
    let message = match state.active_tool_call_id.take() {
        Some(id) => json!({"role": "tool", "tool_call_id": id, "content": text}),
        None => json!({"role": "user", "content": text}),
    };
    state.messages.push(message);
}
