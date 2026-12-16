use tauri::{AppHandle, Manager};

use crate::state::AppState;

pub fn intercepts(is_agent_tab: bool, run_active: bool) -> bool {
    is_agent_tab && run_active
}

pub fn is_agent_page(app: &AppHandle, tab_id: u64) -> bool {
    let state = app.state::<AppState>();
    let active = state.registry().active().map(|tab| tab.id) == Some(tab_id);
    intercepts(active, state.agent_running())
}

pub fn record_event(app: &AppHandle, event: String) {
    app.state::<AppState>().guards().record(event);
}
