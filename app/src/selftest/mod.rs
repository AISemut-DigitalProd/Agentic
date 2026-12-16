mod eval_cases;
mod report;
mod tab_cases;

use std::path::PathBuf;
use std::time::Duration;

use agentic_core::settings::{APP_DIR_NAME, AppPaths};
use serde_json::json;
use tauri::{AppHandle, Webview};

use crate::bridge::eval;
pub use report::{Report, expect_value};

pub const SELF_TEST_FLAG: &str = "--self-test";
const SELF_TEST_DIR_SUFFIX: &str = "selftest";
const READY_POLL_INTERVAL: Duration = Duration::from_millis(100);
const READY_POLL_ATTEMPTS: u32 = 100;
const READY_STATE_JS: &str = "document.readyState";
const READY_STATE_COMPLETE: &str = "complete";

pub fn is_requested() -> bool {
    std::env::args().any(|arg| arg == SELF_TEST_FLAG)
}

pub fn scratch_paths() -> AppPaths {
    AppPaths::at(&scratch_root())
}

fn scratch_root() -> PathBuf {
    std::env::temp_dir().join(format!(
        "{APP_DIR_NAME}-{SELF_TEST_DIR_SUFFIX}-{}",
        std::process::id()
    ))
}

pub fn spawn(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut report = Report::default();
        tab_cases::run(&app, &mut report).await;
        eval_cases::run(&app, &mut report).await;
        let _ = std::fs::remove_dir_all(scratch_root());
        app.exit(report.exit_code());
    });
}

pub async fn wait_until_ready(webview: &Webview) -> Result<(), String> {
    for _ in 0..READY_POLL_ATTEMPTS {
        if eval(webview, READY_STATE_JS).await == Ok(json!(READY_STATE_COMPLETE)) {
            return Ok(());
        }
        tokio::time::sleep(READY_POLL_INTERVAL).await;
    }
    Err(format!("{} never became ready", webview.label()))
}
