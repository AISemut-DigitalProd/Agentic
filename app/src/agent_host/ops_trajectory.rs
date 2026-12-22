use std::path::PathBuf;

use agentic_core::checkpoint::{ExportSelection, export_for_paths};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use crate::state::AppState;

const EXPORT_OP: &str = "exportTrajectory";
const EXPORT_EVENT: &str = "trajectoryExport";
const OUT_KEY: &str = "out";
const SESSION_KEY: &str = "session";
const FORCE_KEY: &str = "force";
const SCREENSHOTS_KEY: &str = "screenshots";
const MESSAGE_IMAGES_KEY: &str = "messageImages";
const MISSING_OUT: &str = "an output path is required";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    if op != EXPORT_OP {
        return false;
    }
    emit(app, EXPORT_EVENT, export(app, payload));
    true
}

fn export(app: &AppHandle, payload: &Value) -> Value {
    let Some(out) = payload[OUT_KEY].as_str().filter(|out| !out.is_empty()) else {
        return json!({"ok": false, "error": MISSING_OUT});
    };
    let selection = ExportSelection {
        session: payload[SESSION_KEY].as_str(),
        include_screenshots: payload[SCREENSHOTS_KEY].as_bool().unwrap_or(false),
        include_message_images: payload[MESSAGE_IMAGES_KEY].as_bool().unwrap_or(false),
        overwrite: payload[FORCE_KEY].as_bool().unwrap_or(false),
    };
    let paths = app.state::<AppState>().paths.clone();
    match export_for_paths(&paths, &selection, &PathBuf::from(out)) {
        Ok(report) => json!({"ok": true, "report": report}),
        Err(error) => json!({"ok": false, "error": error.to_string()}),
    }
}
