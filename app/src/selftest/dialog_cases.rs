use std::time::Instant;

use agentic_core::agent::ActionOutcome;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Webview};

use super::action_cases::check;
use super::executor_driver::ExecutorDriver;
use super::{Report, wait_until_loaded};
use crate::bridge::eval;
use crate::state::AppState;
use crate::tabs::{active_webview, open_tab};

const DIALOGS_URL: &str = "tauri://localhost/selftest/dialogs.html";
const OUT_JS: &str = "document.getElementById('out').textContent";
const FILE_NAME_JS: &str = "(function(){var f=document.getElementById('file-input').files;return f.length?f[0].name:null;})()";
const UPLOAD_SELECTED: &str = "One approved file was selected.";
const SELECT_EXISTING: &str = "Select an existing local file for a secure HTTPS page.";

pub async fn run(app: &AppHandle, report: &mut Report) {
    let webview = match open_dialogs(app).await {
        Ok(webview) => webview,
        Err(error) => return report.record("dialogs_setup", Err(error)),
    };
    let state = app.state::<AppState>();
    state.set_agent_running(true);
    let mut driver = ExecutorDriver::new(app);
    report.record(
        "dialog_confirm_accepted",
        confirm_accepted(app, &webview, &mut driver).await,
    );
    report.record(
        "dialog_confirm_defaults_to_cancel",
        confirm_default(app, &webview, &mut driver).await,
    );
    report.record(
        "dialog_alert_does_not_hang",
        alert(app, &webview, &mut driver).await,
    );
    report.record(
        "dialog_prompt_uses_default_text",
        prompt(app, &webview, &mut driver).await,
    );
    report.record(
        "upload_rejects_non_https_page",
        upload_rejected(&mut driver),
    );
    let staged = staged_upload(app, &webview, &mut driver).await;
    report.record("upload_staged_file_reaches_picker", staged);
    state.set_agent_running(false);
}

async fn open_dialogs(app: &AppHandle) -> Result<Webview, String> {
    open_tab(app, DIALOGS_URL).map_err(|e| e.to_string())?;
    let webview = active_webview(app).ok_or("dialogs tab missing")?;
    wait_until_loaded(&webview, DIALOGS_URL).await?;
    Ok(webview)
}

async fn click_and_read(
    app: &AppHandle,
    webview: &Webview,
    driver: &mut ExecutorDriver,
    selector: &str,
) -> Result<(Value, Vec<String>), String> {
    eval(
        webview,
        "document.getElementById('out').textContent='';true",
    )
    .await?;
    driver
        .complete(&json!({"action": "click", "selector": selector}))
        .await?;
    let out = eval(webview, OUT_JS).await?;
    let events = app.state::<AppState>().guards().drain();
    Ok((out, events))
}

fn queue_dialog(driver: &mut ExecutorDriver, accept: bool) -> Result<(), String> {
    match driver.execute(&json!({"action": "handle_dialog", "accept": accept})) {
        ActionOutcome::Continue { .. } => Ok(()),
        other => Err(format!("handle_dialog gave {other:?}")),
    }
}

async fn confirm_accepted(
    app: &AppHandle,
    webview: &Webview,
    driver: &mut ExecutorDriver,
) -> Result<(), String> {
    queue_dialog(driver, true)?;
    let (out, events) = click_and_read(app, webview, driver, "#confirm-btn").await?;
    check(out == json!("true"), &format!("out {out}"))?;
    let expected = "Confirm dialog 'Proceed?' answered OK".to_string();
    check(events == [expected], &format!("events {events:?}"))
}

async fn confirm_default(
    app: &AppHandle,
    webview: &Webview,
    driver: &mut ExecutorDriver,
) -> Result<(), String> {
    let (out, events) = click_and_read(app, webview, driver, "#confirm-btn").await?;
    check(out == json!("false"), &format!("out {out}"))?;
    let expected = "Confirm dialog 'Proceed?' answered Cancel".to_string();
    check(events == [expected], &format!("events {events:?}"))
}

async fn alert(
    app: &AppHandle,
    webview: &Webview,
    driver: &mut ExecutorDriver,
) -> Result<(), String> {
    let (out, events) = click_and_read(app, webview, driver, "#alert-btn").await?;
    check(out == json!("alerted"), &format!("out {out}"))?;
    let expected = "Alert dialog auto-closed: Heads up".to_string();
    check(events == [expected], &format!("events {events:?}"))
}

async fn prompt(
    app: &AppHandle,
    webview: &Webview,
    driver: &mut ExecutorDriver,
) -> Result<(), String> {
    queue_dialog(driver, true)?;
    let (out, events) = click_and_read(app, webview, driver, "#prompt-btn").await?;
    check(out == json!("AISemut"), &format!("out {out}"))?;
    let expected = "Prompt dialog 'Name?' answered OK".to_string();
    check(events == [expected], &format!("events {events:?}"))
}

fn upload_rejected(driver: &mut ExecutorDriver) -> Result<(), String> {
    let path = std::env::current_exe().map_err(|e| e.to_string())?;
    let action = json!({"action": "upload_file", "path": path});
    match driver.execute(&action) {
        ActionOutcome::Continue { observation } if observation == SELECT_EXISTING => Ok(()),
        other => Err(format!("upload_file gave {other:?}")),
    }
}

async fn staged_upload(
    app: &AppHandle,
    webview: &Webview,
    driver: &mut ExecutorDriver,
) -> Result<(), String> {
    let path = std::env::current_exe().map_err(|e| e.to_string())?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let document = webview.url().map_err(|e| e.to_string())?.to_string();
    app.state::<AppState>()
        .guards()
        .queue_upload(path, document, Instant::now());
    driver
        .complete(&json!({"action": "click", "selector": "#file-input"}))
        .await?;
    let picked = eval(webview, FILE_NAME_JS).await?;
    let events = app.state::<AppState>().guards().drain();
    check(
        picked == json!(name),
        &format!("picked {picked}, events {events:?}"),
    )?;
    check(
        events == [UPLOAD_SELECTED.to_string()],
        &format!("events {events:?}"),
    )
}
