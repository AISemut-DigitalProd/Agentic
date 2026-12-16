use super::ports::AgentUi;
use super::state::AgentState;

pub fn set_status(state: &mut AgentState, ui: &dyn AgentUi, text: &str) {
    state.status_text = text.to_string();
    ui.status(text);
}
