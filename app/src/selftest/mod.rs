mod action_cases;
mod action_specs;
mod dialog_cases;
mod eval_cases;
mod executor_driver;
mod export_cases;
mod form_cases;
mod http_fixture;
mod interaction_cases;
mod interaction_effects;
mod ipc_cases;
mod navigation_cases;
mod output_cases;
mod panel_cases;
mod report;
mod scripted_run;
mod snapshot_cases;
mod tab_cases;
mod visual_cases;
mod webmcp_cases;

use std::path::PathBuf;
use std::time::Duration;

use agentic_core::settings::{APP_DIR_NAME, AppPaths};
use serde_json::json;
use tauri::{AppHandle, Manager, Webview};

use crate::bridge::eval;
use crate::state::AppState;
use crate::tabs::{open_tab, pin_agent_to_active};
use crate::window::layout::PanelMode;
use crate::window::{AGENT_LABEL, MAIN_WINDOW, apply_layout};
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
        start_in_side_layout(&app).await;
        tab_cases::run(&app, &mut report).await;
        eval_cases::run(&app, &mut report).await;
        snapshot_cases::run(&app, &mut report).await;
        ipc_cases::run(&app, &mut report).await;
        panel_cases::run(&app, &mut report).await;
        action_cases::run(&app, &mut report).await;
        interaction_cases::run(&app, &mut report).await;
        dialog_cases::run(&app, &mut report).await;
        visual_cases::run(&app, &mut report).await;
        export_cases::run(&app, &mut report).await;
        output_cases::run(&app, &mut report).await;
        form_cases::run(&app, &mut report).await;
        navigation_cases::run(&app, &mut report).await;
        webmcp_cases::run(&app, &mut report).await;
        let _ = std::fs::remove_dir_all(scratch_root());
        app.exit(report.exit_code());
    });
}

const SIDE_LAYOUT_JS: &str = "panelLayout = LAYOUT_SIDE; renderLayout();";

async fn start_in_side_layout(app: &AppHandle) {
    app.state::<AppState>().set_panel_mode(PanelMode::Side);
    if let Some(window) = app.get_window(MAIN_WINDOW) {
        let _ = apply_layout(&window, PanelMode::Side);
    }
    let Some(panel) = app.get_webview(AGENT_LABEL) else {
        return;
    };
    if wait_until_ready(&panel).await.is_ok() {
        let _ = panel.eval(SIDE_LAYOUT_JS);
    }
}

pub fn open_pinned_tab(app: &AppHandle, url: &str) -> Result<u64, String> {
    let id = open_tab(app, url).map_err(|e| e.to_string())?;
    pin_agent_to_active(app);
    Ok(id)
}

pub async fn wait_until_ready(webview: &Webview) -> Result<(), String> {
    wait_until_loaded(webview, "").await
}

pub async fn wait_until_loaded(webview: &Webview, url_prefix: &str) -> Result<(), String> {
    let probe = format!(
        "{READY_STATE_JS}==='{READY_STATE_COMPLETE}'&&location.href.startsWith({})",
        json!(url_prefix)
    );
    for _ in 0..READY_POLL_ATTEMPTS {
        if eval(webview, &probe).await == Ok(json!(true)) {
            return Ok(());
        }
        tokio::time::sleep(READY_POLL_INTERVAL).await;
    }
    Err(format!("{} never became ready", webview.label()))
}
