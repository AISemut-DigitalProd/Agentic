use serde_json::Value;
use tauri::AppHandle;

use super::panel_ui::emit;
use crate::bridge::recorder::{STATUS_EVENT, current_status, start_recording, stop_recording};

const START_OP: &str = "recorderStart";
const STOP_OP: &str = "recorderStop";
const STATUS_OP: &str = "recorderStatus";

pub fn handle(app: &AppHandle, op: &str, _payload: &Value) -> bool {
    let app = app.clone();
    match op {
        START_OP => {
            tauri::async_runtime::spawn(async move {
                let _ = start_recording(&app).await;
            });
        }
        STOP_OP => {
            tauri::async_runtime::spawn(async move {
                let _ = stop_recording(&app).await;
            });
        }
        STATUS_OP => {
            tauri::async_runtime::spawn(async move {
                let status = current_status(&app).await;
                emit(&app, STATUS_EVENT, status);
            });
        }
        _ => return false,
    }
    true
}
