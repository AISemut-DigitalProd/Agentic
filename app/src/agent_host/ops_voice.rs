use serde_json::json;
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use crate::state::AppState;

const START_OP: &str = "voiceStart";
const STOP_OP: &str = "voiceStop";
const CANCEL_OP: &str = "voiceCancel";
const TRANSCRIPT_EVENT: &str = "voiceTranscript";
const ERROR_EVENT: &str = "voiceError";

pub fn handle(app: &AppHandle, op: &str) -> bool {
    match op {
        START_OP => start(app),
        STOP_OP => stop(app),
        CANCEL_OP => app.state::<AppState>().voice.cancel(),
        _ => return false,
    }
    true
}

fn start(app: &AppHandle) {
    if let Err(error) = app.state::<AppState>().voice.start() {
        emit(app, ERROR_EVENT, json!({ "error": error }));
    }
}

fn stop(app: &AppHandle) {
    let voice = app.state::<AppState>().voice.clone();
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        match voice.finish() {
            Some(Ok(text)) => emit(&app, TRANSCRIPT_EVENT, json!({ "text": text })),
            Some(Err(error)) => emit(&app, ERROR_EVENT, json!({ "error": error })),
            None => {}
        };
    });
}
