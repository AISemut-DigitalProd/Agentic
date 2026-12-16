use serde_json::{Value, json};
use tauri::AppHandle;

use super::action_cases::check;
use super::executor_driver::ExecutorDriver;
use super::{Report, wait_until_loaded};
use crate::bridge::{CONTEXT_JS, eval};
use crate::tabs::{active_webview, open_tab};

const WEBMCP_URL: &str = "tauri://localhost/selftest/webmcp.html";

pub async fn run(app: &AppHandle, report: &mut Report) {
    if let Err(error) = open_fixture(app).await {
        return report.record("webmcp_setup", Err(error));
    }
    report.record(
        "webmcp_polyfill_in_snapshot",
        snapshot_lists_tool(app).await,
    );
    let mut driver = ExecutorDriver::new(app);
    let valid = json!({"size": "L", "extras": ["susu"]});
    report.record(
        "webmcp_call_runs_site_handler",
        expect_text(&mut driver, "order", valid, "\"size\":\"L\"").await,
    );
    report.record(
        "webmcp_enum_rejected",
        expect_text(
            &mut driver,
            "order",
            json!({"size": "XXL"}),
            "must be one of",
        )
        .await,
    );
    report.record(
        "webmcp_nested_item_rejected",
        expect_text(
            &mut driver,
            "order",
            json!({"size": "S", "extras": [1]}),
            "args.extras[0]",
        )
        .await,
    );
    report.record(
        "webmcp_unknown_tool",
        expect_text(&mut driver, "pay", json!({}), "Tool tersedia: [order]").await,
    );
}

async fn open_fixture(app: &AppHandle) -> Result<(), String> {
    open_tab(app, WEBMCP_URL).map_err(|error| error.to_string())?;
    let webview = active_webview(app).ok_or("webmcp tab missing")?;
    wait_until_loaded(&webview, WEBMCP_URL).await
}

async fn snapshot_lists_tool(app: &AppHandle) -> Result<(), String> {
    let webview = active_webview(app).ok_or("webmcp tab missing")?;
    let raw = eval(&webview, CONTEXT_JS).await?;
    let snapshot: Value = serde_json::from_str(raw.as_str().unwrap_or_default())
        .map_err(|error| error.to_string())?;
    let expected = json!([{"name": "order", "description": "Pesan kopi"}]);
    check(
        snapshot["webmcp"] == expected,
        &format!("webmcp {}", snapshot["webmcp"]),
    )
}

async fn expect_text(
    driver: &mut ExecutorDriver,
    tool: &str,
    arguments: Value,
    needle: &str,
) -> Result<(), String> {
    let action = json!({"action": "webmcp", "tool": tool, "arguments": arguments});
    let observation = driver.complete(&action).await?;
    check(
        observation.text.contains(needle),
        &format!("observation {:?} lacks {needle:?}", observation.text),
    )
}
