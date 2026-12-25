use agentic_core::watch::{DEFAULT_WATCH_INTERVAL_SECS, WatchRequest, WatchService, WatchSpec};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::automation_setup::automation_scheduler;
use super::panel_ui::emit;
use super::watch_errors::localize_watch_error;
use super::watch_setup::watch_service;
use crate::state::AppState;

const LIST_OP: &str = "watchList";
const ADD_OP: &str = "watchAdd";
const REMOVE_OP: &str = "watchRemove";
const CHECK_OP: &str = "watchCheck";
const WATCHES_EVENT: &str = "watches";
const CHECKED_EVENT: &str = "watchChecked";
const UNKNOWN_WATCH: &str = "Pantauan tidak ditemukan.";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        LIST_OP => publish(app, Ok(())),
        ADD_OP => publish(app, add(app, payload)),
        REMOVE_OP => publish(app, remove(app, payload)),
        CHECK_OP => check_in_background(app, text(payload, "id")),
        _ => return false,
    }
    true
}

fn text<'a>(payload: &'a Value, key: &str) -> &'a str {
    payload[key].as_str().unwrap_or_default().trim()
}

fn service(app: &AppHandle) -> WatchService {
    watch_service(app, &app.state::<AppState>().paths)
}

fn add(app: &AppHandle, payload: &Value) -> Result<(), String> {
    let request = WatchRequest {
        url: text(payload, "url").to_string(),
        selector: Some(text(payload, "selector").to_string()),
        mark: None,
        condition: text(payload, "condition").to_string(),
        interval_secs: payload["intervalSecs"]
            .as_u64()
            .unwrap_or(DEFAULT_WATCH_INTERVAL_SECS),
    };
    service(app).create(request).map(|_| ())
}

fn remove(app: &AppHandle, payload: &Value) -> Result<(), String> {
    service(app).stop(text(payload, "id"))
}

fn publish(app: &AppHandle, outcome: Result<(), String>) {
    let watches = watches_json(app);
    let payload = match outcome {
        Ok(()) => json!({"ok": true, "watches": watches}),
        Err(error) => {
            json!({"ok": false, "error": localize_watch_error(error), "watches": watches})
        }
    };
    emit(app, WATCHES_EVENT, payload);
}

fn watches_json(app: &AppHandle) -> Vec<Value> {
    let jobs = automation_scheduler(&app.state::<AppState>().paths).list();
    service(app)
        .list()
        .iter()
        .map(|spec| {
            let next_run_at = jobs
                .iter()
                .find(|job| job.id == spec.id)
                .map_or(0, |job| job.next_run_at);
            watch_json(spec, next_run_at)
        })
        .collect()
}

fn watch_json(spec: &WatchSpec, next_run_at: u64) -> Value {
    let mut value = serde_json::to_value(spec).unwrap_or_default();
    value["nextRunAt"] = json!(next_run_at);
    value
}

fn check_in_background(app: &AppHandle, id: &str) {
    let app = app.clone();
    let id = id.to_string();
    std::thread::spawn(move || {
        let payload = check(&app, &id);
        emit(&app, CHECKED_EVENT, payload);
        publish(&app, Ok(()));
    });
}

fn check(app: &AppHandle, id: &str) -> Value {
    let scheduler = automation_scheduler(&app.state::<AppState>().paths);
    let Some(job) = scheduler.list().into_iter().find(|job| job.id == id) else {
        return json!({"id": id, "ok": false, "error": UNKNOWN_WATCH});
    };
    match service(app).run_due(&job) {
        Ok(result) => json!({
            "id": id,
            "ok": true,
            "value": result.value,
            "triggered": result.triggered,
        }),
        Err(error) => json!({"id": id, "ok": false, "error": localize_watch_error(error)}),
    }
}
