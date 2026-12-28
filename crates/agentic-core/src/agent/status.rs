use super::ports::AgentUi;
use super::state::AgentState;
use crate::ui_text::localize;

pub fn set_status(state: &mut AgentState, ui: &dyn AgentUi, text: &str) {
    let text = localize(text);
    state.status_text = text.to_string();
    ui.status(text);
}
