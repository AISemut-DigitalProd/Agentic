use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use agentic_core::agent::{
    ActionOutcome, NO_ACTIVE_TAB, Observation, SCREENSHOT_FAILED, VISUAL_FAILED,
    screenshot_observation, screenshot_ocr_observation, visual_observation,
};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;
use tauri::Manager;

use super::active_page;
use super::completion::send_when_ready;
use super::visual_ocr::{inspect_visual_ocr, ocr_text};
use crate::agent_host::PageExecutor;
use crate::agent_host::panel_ui::emit_log;
use crate::bridge::{snapshot_jpeg, snapshot_png};
use crate::state::AppState;

pub fn screenshot(executor: &PageExecutor) -> ActionOutcome {
    let Some(webview) = active_page(executor) else {
        return no_active_tab();
    };
    let path = evidence_file(executor, "step", "png");
    let has_vision = executor.has_vision;
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let saved = snapshot_png(&webview)
            .await
            .and_then(|bytes| save(&path, bytes));
        let path = path.to_string_lossy().into_owned();
        match saved {
            Ok(bytes) if has_vision => {
                emit_log(&app, &format!("📸 Bukti + vision: {path}"));
                screenshot_observation(&path, Some(STANDARD.encode(bytes)))
            }
            Ok(_) => {
                emit_log(&app, &format!("📸 Bukti + OCR: {path}"));
                let text = ocr_text(&webview, path.clone().into()).await;
                screenshot_ocr_observation(&path, text)
            }
            Err(_) => {
                emit_log(&app, "⚠ Screenshot failed.");
                Observation::new(SCREENSHOT_FAILED, std::time::Instant::now())
            }
        }
    });
    ActionOutcome::Async
}

pub fn inspect_visual(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let Some(webview) = active_page(executor) else {
        return no_active_tab();
    };
    let question = action["question"]
        .as_str()
        .or_else(|| action["prompt"].as_str())
        .unwrap_or_default()
        .trim()
        .to_string();
    if !executor.has_vision {
        return inspect_visual_ocr(executor, webview, question);
    }
    let path = evidence_file(executor, "visual", "jpg");
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let saved = snapshot_jpeg(&webview)
            .await
            .and_then(|bytes| save(&path, bytes));
        let path = path.to_string_lossy().into_owned();
        match saved {
            Ok(bytes) => {
                emit_log(&app, &format!("👁 Snapshot visual dikirim ke model: {path}"));
                visual_observation(&path, &STANDARD.encode(bytes), &question)
            }
            Err(_) => {
                emit_log(&app, "⚠ Visual snapshot failed.");
                Observation::new(VISUAL_FAILED, std::time::Instant::now())
            }
        }
    });
    ActionOutcome::Async
}

pub(super) fn evidence_file(executor: &PageExecutor, prefix: &str, extension: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or_default();
    let dir = executor.app.state::<AppState>().paths.evidence_dir();
    dir.join(format!("{prefix}-{stamp}.{extension}"))
}

pub(super) fn save(path: &Path, bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, &bytes).map_err(|e| e.to_string())?;
    Ok(bytes)
}

pub(super) fn no_active_tab() -> ActionOutcome {
    ActionOutcome::Stop {
        reason: NO_ACTIVE_TAB.into(),
    }
}
