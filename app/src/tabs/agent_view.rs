use tauri::{AppHandle, Manager, Webview};

use super::views::{active_webview, tab_id_of, tab_label};
use crate::state::AppState;

pub fn agent_webview(app: &AppHandle) -> Option<Webview> {
    let state = app.state::<AppState>();
    if let Some(webview) = state
        .agent_tab()
        .and_then(|id| app.get_webview(&tab_label(id)))
    {
        return Some(webview);
    }
    let webview = active_webview(app)?;
    state.pin_agent_tab(tab_id_of(webview.label()));
    Some(webview)
}

pub fn pin_agent_to_active(app: &AppHandle) {
    let state = app.state::<AppState>();
    let active = state.registry().active().map(|tab| tab.id);
    state.pin_agent_tab(active);
}

pub fn pin_agent_tab(app: &AppHandle, id: u64) {
    app.state::<AppState>().pin_agent_tab(Some(id));
}

pub fn unpin_closed_tab(app: &AppHandle, id: u64) {
    let state = app.state::<AppState>();
    if state.agent_tab() == Some(id) {
        state.pin_agent_tab(None);
    }
}
