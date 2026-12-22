use agentic_core::agent::LlmBridge;
use agentic_core::skills::{Recording, SkillLibrary, learn_from_recording};
use serde_json::Value;
use tauri::{AppHandle, Manager};

use super::eval;
use crate::agent_host::AgentHost;
use crate::agent_host::panel_ui::emit_log;
use crate::state::AppState;
use crate::tabs::active_webview;

pub const RECORDER_JS: &str = include_str!("../../assets/js/recorder.js");

const START_RECORDING_JS: &str = "window.__agenticRecorder.start()";
const STOP_RECORDING_JS: &str = "window.__agenticRecorder ? window.__agenticRecorder.stop() : ''";
const NO_PAGE: &str = "Tidak ada halaman aktif untuk direkam";
const NO_RECORDING: &str = "Tidak ada rekaman yang sedang berjalan";
const MODEL_NOT_READY: &str = "Model AI belum siap, coba lagi sebentar lagi";
const RECORDING_STARTED: &str = "Merekam contoh dimulai. Lakukan tugasnya lalu tekan berhenti.";
const LEARNING_STARTED: &str = "Rekaman selesai, sedang dipelajari...";
const SKILL_SAVED_PREFIX: &str = "Skill dari contoh tersimpan: ";
const LEARN_FAILED_PREFIX: &str = "Gagal mempelajari contoh: ";

#[tauri::command]
pub async fn recorder_start(app: AppHandle) -> Result<(), String> {
    let webview = active_webview(&app).ok_or(NO_PAGE)?;
    eval(&webview, RECORDER_JS).await?;
    eval(&webview, START_RECORDING_JS).await?;
    emit_log(&app, RECORDING_STARTED);
    Ok(())
}

#[tauri::command]
pub async fn recorder_stop(app: AppHandle) -> Result<(), String> {
    let webview = active_webview(&app).ok_or(NO_PAGE)?;
    let raw = eval(&webview, STOP_RECORDING_JS).await?;
    let recording = parse_recording(&raw)?;
    let bridge = current_bridge(&app).ok_or(MODEL_NOT_READY)?;
    emit_log(&app, LEARNING_STARTED);
    let library = skill_library(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let outcome = learn_from_recording(&bridge, &library, &recording);
        emit_log(&app, &learn_message(outcome));
    });
    Ok(())
}

fn parse_recording(raw: &Value) -> Result<Recording, String> {
    let text = raw
        .as_str()
        .filter(|text| !text.is_empty())
        .ok_or(NO_RECORDING)?;
    let json: Value = serde_json::from_str(text).map_err(|error| error.to_string())?;
    Recording::from_json(&json)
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

fn learn_message(outcome: Result<std::path::PathBuf, String>) -> String {
    match outcome {
        Ok(path) => format!("{SKILL_SAVED_PREFIX}{}", path.display()),
        Err(error) => format!("{LEARN_FAILED_PREFIX}{error}"),
    }
}
