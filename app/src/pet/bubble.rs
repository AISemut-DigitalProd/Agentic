use agentic_core::pet::format_agent_bubble;
use tauri::{AppHandle, Emitter, Manager};

use super::window::PET_LABEL;

const SPEAK_EVENT: &str = "petSpeak";

pub fn announce(app: &AppHandle, line: &str) {
    let Some(bubble) = format_agent_bubble(line) else {
        return;
    };
    if app.get_webview_window(PET_LABEL).is_none() {
        return;
    }
    let _ = app.emit_to(PET_LABEL, SPEAK_EVENT, bubble);
}
