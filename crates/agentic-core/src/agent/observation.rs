use serde_json::json;

use super::state::AgentState;
use crate::context::{spill_tool_result, spillover_dir, turn_chars_used};
use crate::safety::redact_secrets;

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
        Some(id) => json!({"role": "tool", "tool_call_id": id, "content": text}),
        None => json!({"role": "user", "content": text}),
    };
    state.messages.push(message);
}
