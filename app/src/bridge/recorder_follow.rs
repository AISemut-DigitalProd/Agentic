use std::time::Duration;

use agentic_core::skills::RecorderPhase;
use tauri::{AppHandle, Manager, Url, Webview};

use super::eval_with_timeout;
use crate::state::AppState;
use crate::tabs::{tab_id_of, tab_label};

const DRAIN_RECORDING_JS: &str = "window.__agenticRecorder ? window.__agenticRecorder.drain() : ''";
const RESUME_RECORDING_JS: &str =
    "window.__agenticRecorder ? window.__agenticRecorder.resume() : false";
const DRAIN_TIMEOUT: Duration = Duration::from_millis(1500);

pub fn follow_navigation(app: &AppHandle, tab_id: u64, url: &Url) {
    if !records_tab(app, tab_id) {
        return;
    }
    let Some(webview) = app.get_webview(&tab_label(tab_id)) else {
        return;
    };
    let app = app.clone();
    let target = url.to_string();
    tauri::async_runtime::spawn(async move {
        let session = &app.state::<AppState>().recorder;
        if let Ok(raw) = eval_with_timeout(&webview, DRAIN_RECORDING_JS, DRAIN_TIMEOUT).await {
            session.carry_page_events(&raw);
        }
        session.note_navigation(&target);
    });
}

pub fn resume_after_load(webview: &Webview) {
    let app = webview.app_handle();
    let Some(tab_id) = tab_id_of(webview.label()) else {
        return;
    };
    if !records_tab(app, tab_id) {
        return;
    }
    let webview = webview.clone();
    tauri::async_runtime::spawn(async move {
        let _ = eval_with_timeout(&webview, RESUME_RECORDING_JS, DRAIN_TIMEOUT).await;
    });
}

fn records_tab(app: &AppHandle, tab_id: u64) -> bool {
    let state = app.state::<AppState>();
    state.recorder.phase() == RecorderPhase::Recording && state.agent_tab() == Some(tab_id)
}
