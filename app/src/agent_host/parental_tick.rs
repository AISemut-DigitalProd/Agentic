use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::json;
use tauri::{AppHandle, Emitter, Manager};

use super::HostRuntime;
use super::ops_parental::{emit_blocked, emit_status};
use super::ops_runtime::with_runtime;
use crate::state::AppState;
use crate::window::AGENT_LABEL;

const REPORT_CHECK_EVERY_TICKS: u64 = 120;
const QUOTA_KIND: &str = "quota";
const REPORT_READY_EVENT: &str = "parentalReportReady";

static TICKS: AtomicU64 = AtomicU64::new(0);

pub fn run(app: &AppHandle) {
    let service = app.state::<AppState>().parental.clone();
    if let Some(message) = service.usage_tick() {
        with_runtime(app, HostRuntime::stop);
        emit_blocked(app, QUOTA_KIND, &message, json!({}));
        emit_status(app, &service);
    }
    let tick = TICKS.fetch_add(1, Ordering::Relaxed);
    if !tick.is_multiple_of(REPORT_CHECK_EVERY_TICKS) {
        return;
    }
    if let Some(report) = service.due_report() {
        let _ = app.emit_to(AGENT_LABEL, REPORT_READY_EVENT, json!({"day": report.day}));
    }
}
