use serde_json::json;
use tauri::{AppHandle, Manager};

use super::{Report, expect_value, wait_until_ready};
use crate::bridge::eval;
use crate::window::AGENT_LABEL;

const CASE_NAME: &str = "panel_renders_log_stream_status";
const DRIVE_PANEL_JS: &str =
    "agentLog('▶ halo');agentStream('pikir','');agentStatus('Running');agentLog('✅ selesai');null";
const BUBBLE_COUNT_JS: &str = "document.querySelectorAll('#chat .msg, #chat .ag-result').length";
const LIVE_LINE_COUNT_JS: &str = "document.querySelectorAll('.sline.live').length";
const STATUS_TEXT_JS: &str = "document.getElementById('agentState').textContent";
const EXPECTED_BUBBLES: u32 = 2;
const EXPECTED_LIVE_LINES: u32 = 0;
const EXPECTED_STATUS: &str = "Running";

pub async fn run(app: &AppHandle, report: &mut Report) {
    report.record(CASE_NAME, renders_log_stream_status(app).await);
}

async fn renders_log_stream_status(app: &AppHandle) -> Result<(), String> {
    let panel = app
        .get_webview(AGENT_LABEL)
        .ok_or_else(|| format!("{AGENT_LABEL} missing"))?;
    wait_until_ready(&panel).await?;
    eval(&panel, DRIVE_PANEL_JS).await?;
    expect_value(eval(&panel, BUBBLE_COUNT_JS).await, json!(EXPECTED_BUBBLES))
        .map_err(|e| format!("bubbles: {e}"))?;
    expect_value(
        eval(&panel, LIVE_LINE_COUNT_JS).await,
        json!(EXPECTED_LIVE_LINES),
    )
    .map_err(|e| format!("live lines: {e}"))?;
    expect_value(eval(&panel, STATUS_TEXT_JS).await, json!(EXPECTED_STATUS))
        .map_err(|e| format!("status: {e}"))
}
