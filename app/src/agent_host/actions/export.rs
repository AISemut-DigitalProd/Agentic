use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use agentic_core::agent::{ActionOutcome, Observation};
use agentic_core::files::artifact_stem;
use serde_json::Value;
use tauri::Manager;

use super::active_page;
use super::completion::send_when_ready;
use super::visual::{no_active_tab, save};
use crate::agent_host::PageExecutor;
use crate::agent_host::panel_ui::emit_log;
use crate::bridge::{print_pdf, snapshot_png};
use crate::state::AppState;

const DEFAULT_NAME: &str = "page";

pub fn export_pdf(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let Some(webview) = active_page(executor) else {
        return no_active_tab();
    };
    let path = artifact_path(executor, action, "pdf");
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let shown = path.to_string_lossy().into_owned();
        let text = match print_pdf(&webview, &path).await {
            Ok(()) => {
                emit_log(&app, &format!("▤ PDF {shown}"));
                format!("export_pdf OK: {shown}")
            }
            Err(error) => {
                emit_log(&app, "export_pdf failed");
                format!("export_pdf failed: {error}")
            }
        };
        Observation::new(text, Instant::now())
    });
    ActionOutcome::Async
}

pub fn export_image(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let Some(webview) = active_page(executor) else {
        return no_active_tab();
    };
    let path = artifact_path(executor, action, "png");
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let shown = path.to_string_lossy().into_owned();
        let saved = snapshot_png(&webview)
            .await
            .and_then(|bytes| save(&path, bytes));
        let text = match saved {
            Ok(_) => {
                emit_log(&app, &format!("▣ PNG {shown}"));
                format!("export_image OK: {shown}")
            }
            Err(error) => {
                emit_log(&app, "export_image failed");
                format!("export_image failed: {error}")
            }
        };
        Observation::new(text, Instant::now())
    });
    ActionOutcome::Async
}

fn artifact_path(executor: &PageExecutor, action: &Value, extension: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default();
    let stem = artifact_stem(action["name"].as_str().unwrap_or(DEFAULT_NAME), stamp);
    let dir = executor.app.state::<AppState>().paths.artifacts_dir();
    let _ = std::fs::create_dir_all(&dir);
    dir.join(format!("{stem}.{extension}"))
}
