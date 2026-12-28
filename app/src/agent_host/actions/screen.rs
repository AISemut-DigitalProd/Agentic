use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use agentic_core::agent::{ActionOutcome, Observation};
use agentic_linux::desktop::{ScreenView, capture_screen, screen_report};
use agentic_linux::ocr::{png_size, recognize};
use tauri::Manager;

use super::completion::send_when_ready;
use super::desktop::control;
use crate::agent_host::PageExecutor;
use crate::agent_host::panel_ui::emit_log;
use crate::state::AppState;

const SCREENS_DIR: &str = "screens";
const SCREEN_PREFIX: &str = "screen";

pub(super) fn screen_target(executor: &PageExecutor, prefix: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or_default();
    let data_dir = executor.app.state::<AppState>().paths.data_dir.clone();
    data_dir
        .join(SCREENS_DIR)
        .join(format!("{prefix}-{stamp}.png"))
}

pub fn screen_text(executor: &PageExecutor) -> ActionOutcome {
    let target = screen_target(executor, SCREEN_PREFIX);
    let desktop = control(executor);
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let (area, cursor) = desktop.live_view();
        let shot = match capture_screen(&target).await {
            Ok(path) => path,
            Err(error) => {
                emit_log(&app, "◉ screen_text failed");
                return Observation::new(format!("Error: {error}"), Instant::now());
            }
        };
        emit_log(&app, &format!("◉ screen_text {}", shot.display()));
        let image_size = std::fs::read(&shot)
            .ok()
            .and_then(|bytes| png_size(&bytes))
            .unwrap_or_default();
        let lines = tokio::task::spawn_blocking(move || recognize(&shot))
            .await
            .map_err(|error| error.to_string())
            .and_then(|result| result);
        let view = ScreenView {
            image_size,
            area,
            cursor,
        };
        let report = match lines {
            Ok(lines) => screen_report(&view, &lines),
            Err(error) => format!("{}\nOCR failed: {error}", screen_report(&view, &[])),
        };
        Observation::new(report, Instant::now()).verified(true)
    });
    ActionOutcome::Async
}
