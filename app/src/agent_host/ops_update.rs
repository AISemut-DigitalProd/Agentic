use agentic_core::update::{
    PrefetchedRelease, UpdateStatus, check_for_update, fetch_latest_release,
};
use serde_json::{Value, json};
use tauri::AppHandle;

use super::panel_ui::emit;

const UPDATE_OP: &str = "updateCheck";
const UPDATE_EVENT: &str = "updateStatus";
const URL_KEY: &str = "url";
const MISSING_URL: &str = "no release url is configured";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    if op != UPDATE_OP {
        return false;
    }
    let url = payload[URL_KEY].as_str().unwrap_or_default().to_string();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        emit(&app, UPDATE_EVENT, check(&url).await);
    });
    true
}

async fn check(url: &str) -> Value {
    if url.is_empty() {
        return json!({"ok": false, "error": MISSING_URL});
    }
    let release = match fetch_latest_release(url).await {
        Ok(release) => release,
        Err(error) => return json!({"ok": false, "error": error}),
    };
    match check_for_update(&PrefetchedRelease(release), CURRENT_VERSION) {
        Ok(UpdateStatus::UpToDate) => {
            json!({"ok": true, "current": CURRENT_VERSION, "updateAvailable": false})
        }
        Ok(UpdateStatus::UpdateAvailable(info)) => json!({
            "ok": true,
            "current": CURRENT_VERSION,
            "updateAvailable": true,
            "version": info.version,
            "notes": info.notes,
        }),
        Err(error) => json!({"ok": false, "error": error}),
    }
}
