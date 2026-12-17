use std::path::{Path, PathBuf};
use std::time::Instant;

use agentic_core::agent::{ActionOutcome, Observation, VISUAL_FAILED, visual_ocr_observation};
use agentic_linux::desktop::SCREEN_TEXT_CHARS;
use agentic_linux::ocr::{format_lines, png_size, recognize, scale_lines};
use tauri::Webview;

use super::completion::send_when_ready;
use super::visual::{evidence_file, save};
use crate::agent_host::PageExecutor;
use crate::agent_host::panel_ui::emit_log;
use crate::bridge::{eval, snapshot_png};

const VIEWPORT_WIDTH_JS: &str = "window.innerWidth";
const UNSCALED: f64 = 1.0;

pub async fn ocr_text(webview: &Webview, path: PathBuf) -> Result<String, String> {
    let factor = device_scale(webview, &path).await;
    tokio::task::spawn_blocking(move || recognize(&path))
        .await
        .map_err(|error| error.to_string())?
        .map(|lines| format_lines(&scale_lines(&lines, factor), SCREEN_TEXT_CHARS))
}

async fn device_scale(webview: &Webview, path: &Path) -> f64 {
    let image_width = std::fs::read(path)
        .ok()
        .and_then(|bytes| png_size(&bytes))
        .map(|(width, _)| f64::from(width));
    let css_width = eval(webview, VIEWPORT_WIDTH_JS)
        .await
        .ok()
        .and_then(|value| value.as_f64());
    match (image_width, css_width) {
        (Some(image), Some(css)) if css > 0.0 => image / css,
        _ => UNSCALED,
    }
}

pub fn inspect_visual_ocr(
    executor: &PageExecutor,
    webview: Webview,
    question: String,
) -> ActionOutcome {
    executor.log("⚠ No vision model configured; reading the viewport with OCR.");
    let path = evidence_file(executor, "visual", "png");
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let saved = snapshot_png(&webview)
            .await
            .and_then(|bytes| save(&path, bytes));
        if saved.is_err() {
            emit_log(&app, "⚠ Visual snapshot failed.");
            return Observation::new(VISUAL_FAILED, Instant::now());
        }
        let shown = path.to_string_lossy().into_owned();
        emit_log(&app, &format!("👁 OCR snapshot: {shown}"));
        let text = ocr_text(&webview, path).await;
        visual_ocr_observation(&shown, &question, text)
    });
    ActionOutcome::Async
}
