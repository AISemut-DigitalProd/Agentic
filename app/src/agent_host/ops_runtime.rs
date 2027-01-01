use serde_json::json;
use tauri::{AppHandle, Emitter, Manager};

use super::{AgentHost, HostRuntime};
use crate::state::AppState;
#[cfg(not(target_os = "macos"))]
use crate::tabs::show_only_active;
use crate::window::layout::PanelMode;
use crate::window::{MAIN_WINDOW, TAB_STRIP_LABEL, apply_layout};

const FULL_MODE: &str = "full";
const SPLIT_MODE: &str = "split";
const IDE_MODE: &str = "ide";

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
    let mode_enum = match mode {
        FULL_MODE => PanelMode::Full,
        SPLIT_MODE => PanelMode::Split,
        IDE_MODE => PanelMode::Ide,
        _ => PanelMode::Side,
    };
    let mode_str = match mode_enum {
        PanelMode::Full => "full",
        PanelMode::Split => "split",
        PanelMode::Ide => "ide",
        PanelMode::Side => "side",
    };
    app.state::<AppState>().set_panel_mode(mode_enum);
    if let Some(window) = app.get_window(MAIN_WINDOW) {
        let _ = apply_layout(&window, mode_enum);
    }
    let _ = app.emit_to(TAB_STRIP_LABEL, "layoutChanged", json!({ "mode": mode_str }));
    #[cfg(not(target_os = "macos"))]
    let _ = show_only_active(app);
}
