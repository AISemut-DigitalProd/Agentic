use agentic_core::memory::profile::ProfileLifecycle;
use tauri::{AppHandle, Manager};

use super::panel_ui::emit_log;
use crate::state::AppState;

const TIDIED_LOG: &str = "User profile was tidied automatically.";
const LEARNED_LOG_PREFIX: &str = "User profile learned a new entry: ";

pub fn lifecycle(app: &AppHandle) -> ProfileLifecycle {
    ProfileLifecycle::in_dir(&app.state::<AppState>().paths.memory_dir())
}

pub fn begin(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if let Ok(report) = lifecycle(&app).start_session()
            && report.tidied
        {
            emit_log(&app, TIDIED_LOG);
        }
    });
}

pub fn end(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if let Ok(report) = lifecycle(&app).end_session()
            && report.learned > 0
        {
            emit_log(&app, &format!("{LEARNED_LOG_PREFIX}{}", report.learned));
        }
    });
}
