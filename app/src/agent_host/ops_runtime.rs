use tauri::{AppHandle, Manager};

use super::{AgentHost, HostRuntime};
use crate::state::AppState;
use crate::tabs::show_only_active;
use crate::window::layout::PanelMode;
use crate::window::{MAIN_WINDOW, apply_layout};

const FULL_MODE: &str = "full";
const SPLIT_MODE: &str = "split";

pub(super) fn sync_running(app: &AppHandle) {
    let running = app
        .state::<AgentHost>()
        .runtime()
        .as_ref()
        .is_some_and(|rt| rt.state.running);
    app.state::<AppState>().set_agent_running(running);
}

pub(super) fn with_runtime(app: &AppHandle, action: impl FnOnce(&mut HostRuntime)) {
    if let Some(runtime) = app.state::<AgentHost>().runtime().as_mut() {
        action(runtime);
    }
}

pub(super) fn set_layout(app: &AppHandle, mode: &str) {
    let mode = match mode {
        FULL_MODE => PanelMode::Full,
        SPLIT_MODE => PanelMode::Split,
        _ => PanelMode::Side,
    };
    app.state::<AppState>().set_panel_mode(mode);
    if let Some(window) = app.get_window(MAIN_WINDOW) {
        let _ = apply_layout(&window, mode);
    }
    let _ = show_only_active(app);
}
