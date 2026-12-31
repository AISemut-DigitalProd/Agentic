use std::sync::Arc;

use agentic_core::parental::{ParentalError, ParentalService, queue_json, report_json};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::HostRuntime;
use super::ops_runtime::with_runtime;
use super::panel_ui::{emit, emit_log};
use crate::state::AppState;

const STATUS_OP: &str = "parentalStatus";
const SETUP_OP: &str = "parentalSetup";
const UNLOCK_OP: &str = "parentalUnlock";
const LOCK_OP: &str = "parentalLock";
const POLICY_SAVE_OP: &str = "parentalPolicySave";
const QUEUE_OP: &str = "parentalQueue";
const DECIDE_OP: &str = "parentalDecide";
const REPORT_OP: &str = "parentalReport";
const CHANGE_PIN_OP: &str = "parentalChangePin";
const EXTRA_TIME_OP: &str = "parentalExtraTime";
const STATUS_EVENT: &str = "parentalStatus";
const RESULT_EVENT: &str = "parentalResult";
const QUEUE_EVENT: &str = "parentalQueue";
const REPORT_EVENT: &str = "parentalReport";
const BLOCKED_EVENT: &str = "parentalBlocked";
const PIN_KEY: &str = "pin";
const POLICY_KEY: &str = "policy";
const ID_KEY: &str = "id";
const ALLOW_KEY: &str = "allow";
const DAY_KEY: &str = "day";
const MINUTES_KEY: &str = "minutes";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    let service = app.state::<AppState>().parental.clone();
    match op {
        STATUS_OP => {}
        SETUP_OP => finish(app, op, service.setup(text(payload, PIN_KEY))),
        UNLOCK_OP => finish(app, op, service.unlock(text(payload, PIN_KEY))),
        LOCK_OP => lock(app, &service),
        POLICY_SAVE_OP => finish(
            app,
            op,
            service.save_policy(&payload[POLICY_KEY]).map(|_| ()),
        ),
        DECIDE_OP => decide(app, &service, payload),
        CHANGE_PIN_OP => finish(app, op, service.change_pin(text(payload, PIN_KEY))),
        EXTRA_TIME_OP => finish(app, op, service.grant_extra_time(minutes(payload))),
        QUEUE_OP => return emit_queue(app, &service),
        REPORT_OP => return emit_report(app, &service, payload),
        _ => return false,
    }
    emit_status(app, &service);
    true
}

pub fn emit_blocked(app: &AppHandle, kind: &str, message: &str, detail: Value) {
    emit_log(app, message);
    emit(
        app,
        BLOCKED_EVENT,
        json!({"kind": kind, "message": message, "detail": detail}),
    );
}

pub fn emit_status(app: &AppHandle, service: &Arc<ParentalService>) {
    emit(app, STATUS_EVENT, service.status_json());
}

fn lock(app: &AppHandle, service: &Arc<ParentalService>) {
    let result = service.lock();
    if result.is_ok() {
        with_runtime(app, HostRuntime::stop);
    }
    finish(app, LOCK_OP, result);
}

fn decide(app: &AppHandle, service: &Arc<ParentalService>, payload: &Value) {
    let id = payload[ID_KEY].as_u64().unwrap_or_default();
    let allow = payload[ALLOW_KEY].as_bool().unwrap_or_default();
    finish(app, DECIDE_OP, service.decide(id, allow));
}

fn emit_queue(app: &AppHandle, service: &Arc<ParentalService>) -> bool {
    let payload = match service.queue() {
        Ok(entries) => json!({"ok": true, "queue": queue_json(&entries)}),
        Err(error) => failure(&error),
    };
    emit(app, QUEUE_EVENT, payload);
    true
}

fn emit_report(app: &AppHandle, service: &Arc<ParentalService>, payload: &Value) -> bool {
    let day = payload[DAY_KEY].as_u64();
    let result = match service.report(day) {
        Ok(report) => json!({"ok": true, "report": report_json(&report)}),
        Err(error) => failure(&error),
    };
    emit(app, REPORT_EVENT, result);
    true
}

fn finish(app: &AppHandle, op: &str, result: Result<(), ParentalError>) {
    let payload = match result {
        Ok(()) => json!({"op": op, "ok": true}),
        Err(error) => {
            let mut payload = failure(&error);
            payload["op"] = json!(op);
            payload
        }
    };
    emit(app, RESULT_EVENT, payload);
}

fn failure(error: &ParentalError) -> Value {
    let mut payload = json!({"ok": false, "code": error.code(), "error": error.to_string()});
    if let ParentalError::LockedOut { until } = error {
        payload["lockedUntil"] = json!(until);
    }
    payload
}

fn minutes(payload: &Value) -> u32 {
    let requested = payload[MINUTES_KEY].as_u64().unwrap_or_default();
    u32::try_from(requested).unwrap_or_default()
}

fn text<'a>(payload: &'a Value, key: &str) -> &'a str {
    payload[key].as_str().unwrap_or_default()
}
