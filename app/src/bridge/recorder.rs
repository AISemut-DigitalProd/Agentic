use agentic_core::agent::LlmBridge;
use agentic_core::skills::{
    LearnedExample, NO_RECORDING_RUNNING, RecorderPhase, SkillLibrary, learn_example,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Webview};

use super::eval;
use crate::agent_host::AgentHost;
use crate::agent_host::panel_ui::{emit, emit_log};
use crate::state::AppState;
use crate::tabs::{agent_webview, pin_agent_to_active};
use crate::window::shell_guard::require_shell;

pub const RECORDER_JS: &str = concat!(
    "(() => {\nif (window.__agenticRecorder) return;\n",
    include_str!("../../assets/js/recorder_dom.js"),
    include_str!("../../assets/js/recorder.js"),
    "})();\n"
);

pub const STATUS_EVENT: &str = "recorderStatus";
pub const RESULT_EVENT: &str = "recorderResult";
const START_RECORDING_JS: &str = "window.__agenticRecorder.start()";
const STOP_RECORDING_JS: &str = "window.__agenticRecorder ? window.__agenticRecorder.stop() : ''";
const STATUS_RECORDING_JS: &str =
    "window.__agenticRecorder ? window.__agenticRecorder.status() : null";
const NO_PAGE: &str = "Tidak ada halaman aktif untuk direkam";
const MODEL_NOT_READY: &str = "Model AI belum siap, coba lagi sebentar lagi";
const LEARN_TASK_FAILED: &str = "Proses belajar terhenti tiba-tiba";
const RECORDING_STARTED: &str = "Merekam contoh dimulai. Lakukan tugasnya lalu tekan berhenti.";
const LEARNING_STARTED: &str = "Rekaman selesai, sedang dipelajari...";
const SKILL_SAVED_PREFIX: &str = "Skill dari contoh tersimpan: ";
const LEARN_FAILED_PREFIX: &str = "Gagal mempelajari contoh: ";

#[tauri::command]
pub async fn recorder_start(app: AppHandle, webview: Webview) -> Result<(), String> {
    require_shell(&webview)?;
    start_recording(&app).await
}

#[tauri::command]
pub async fn recorder_stop(app: AppHandle, webview: Webview) -> Result<LearnedExample, String> {
    require_shell(&webview)?;
    stop_recording(&app).await
}

pub async fn start_recording(app: &AppHandle) -> Result<(), String> {
    let session = &app.state::<AppState>().recorder;
    session
        .begin()
        .inspect_err(|error| emit_failure(app, error))?;
    if let Err(error) = begin_in_page(app).await {
        session.abort();
        emit_failure(app, &error);
        return Err(error);
    }
    emit_log(app, RECORDING_STARTED);
    emit_phase(app);
    Ok(())
}

pub async fn stop_recording(app: &AppHandle) -> Result<LearnedExample, String> {
    if app.state::<AppState>().recorder.phase() != RecorderPhase::Recording {
        emit_failure(app, NO_RECORDING_RUNNING);
        return Err(NO_RECORDING_RUNNING.to_string());
    }
    let outcome = learn_stopped_recording(app).await;
    app.state::<AppState>().recorder.abort();
    match &outcome {
        Ok(learned) => {
            emit_log(app, &format!("{SKILL_SAVED_PREFIX}{}", learned.name));
            emit(
                app,
                RESULT_EVENT,
                json!({"ok": true, "name": learned.name, "path": learned.path}),
            );
        }
        Err(error) => {
            emit_log(app, &format!("{LEARN_FAILED_PREFIX}{error}"));
            emit(app, RESULT_EVENT, json!({"ok": false, "error": error}));
        }
    }
    emit_phase(app);
    outcome
}

pub async fn current_status(app: &AppHandle) -> Value {
    let phase = app.state::<AppState>().recorder.phase();
    let events = recorded_event_count(app).await;
    json!({"ok": true, "phase": phase, "events": events})
}

async fn begin_in_page(app: &AppHandle) -> Result<(), String> {
    pin_agent_to_active(app);
    let webview = agent_webview(app).ok_or(NO_PAGE)?;
    eval(&webview, RECORDER_JS).await?;
    eval(&webview, START_RECORDING_JS).await?;
    Ok(())
}

async fn learn_stopped_recording(app: &AppHandle) -> Result<LearnedExample, String> {
    let webview = agent_webview(app).ok_or(NO_PAGE)?;
    let raw = eval(&webview, STOP_RECORDING_JS).await?;
    let recording = app.state::<AppState>().recorder.finish_recording(&raw)?;
    let bridge = current_bridge(app).ok_or(MODEL_NOT_READY)?;
    emit_log(app, LEARNING_STARTED);
    emit_phase(app);
    let library = skill_library(app);
    tauri::async_runtime::spawn_blocking(move || learn_example(&bridge, &library, &recording))
        .await
        .map_err(|_| LEARN_TASK_FAILED.to_string())?
}

async fn recorded_event_count(app: &AppHandle) -> u64 {
    let Some(webview) = agent_webview(app) else {
        return 0;
    };
    eval(&webview, STATUS_RECORDING_JS)
        .await
        .map(|status| status["events"].as_u64().unwrap_or_default())
        .unwrap_or_default()
}

fn emit_phase(app: &AppHandle) {
    let phase = app.state::<AppState>().recorder.phase();
    emit(app, STATUS_EVENT, json!({"ok": true, "phase": phase}));
}

fn emit_failure(app: &AppHandle, error: &str) {
    emit(app, STATUS_EVENT, json!({"ok": false, "error": error}));
}

fn current_bridge(app: &AppHandle) -> Option<LlmBridge> {
    let host = app.state::<AgentHost>();
    let guard = host.runtime();
    guard.as_ref().map(|runtime| runtime.llm().bridge().clone())
}

fn skill_library(app: &AppHandle) -> SkillLibrary {
    let paths = &app.state::<AppState>().paths;
    SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file())
}
