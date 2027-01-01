use serde_json::{Value, json};
use tauri::{AppHandle, Webview};

use super::Report;
use super::action_cases::{check, open_actions_fixture};
use super::executor_driver::ExecutorDriver;
use super::interaction_effects::{RESET_JS, effect_case, effect_cases};
use crate::bridge::{CONTEXT_JS, eval};

const COUNTER_LABEL: &str = "Add one";
const REVEAL_LATE_JS: &str = "window.revealLater(500)";

pub async fn run(app: &AppHandle, report: &mut Report) {
    let webview = match open_actions_fixture(app).await {
        Ok(webview) => webview,
        Err(error) => return report.record("interaction_setup", Err(error)),
    };
    let mut driver = ExecutorDriver::new(app);
    report.record("c03_click_ref", click_ref(&webview, &mut driver).await);
    let cases = match effect_cases(&webview).await {
        Ok(cases) => cases,
        Err(error) => return report.record("interaction_setup", Err(error)),
    };
    for (name, action, effect, expected) in cases {
        let result = effect_case(&webview, &mut driver, &action, effect, &expected).await;
        report.record(name, result);
    }
    report.record(
        "batch_returns_joined_results",
        batch(&webview, &mut driver).await,
    );
    report.record(
        "wait_selector_reports_found",
        wait_selector(&webview, &mut driver).await,
    );
    report.record(
        "navigation_during_click_completes",
        navigation_during_click(&webview, &mut driver).await,
    );
}

async fn click_ref(webview: &Webview, driver: &mut ExecutorDriver) -> Result<(), String> {
    eval(webview, RESET_JS).await?;
    let raw = eval(webview, CONTEXT_JS).await?;
    let snapshot: Value =
        serde_json::from_str(raw.as_str().unwrap_or_default()).map_err(|e| e.to_string())?;
    let reference = snapshot["elements"]
        .as_array()
        .and_then(|items| items.iter().find(|e| e["label"] == COUNTER_LABEL))
        .and_then(|item| item["ref"].as_str())
        .ok_or("counter ref missing")?
        .to_string();
    let observation = driver
        .complete(&json!({"action": "click", "ref": reference}))
        .await?;
    let wanted = format!("Hasil aksi click: clicked {reference}");
    check(
        observation.text == wanted,
        &format!("got {:?}", observation.text),
    )?;
    let count = eval(webview, "document.getElementById('count').textContent").await?;
    check(count == json!("1"), &format!("count {count}"))
}

async fn batch(webview: &Webview, driver: &mut ExecutorDriver) -> Result<(), String> {
    eval(webview, RESET_JS).await?;
    let click = json!({"action": "click", "selector": "#counter-btn"});
    let action = json!({"action": "batch", "delay_ms": 80, "steps": [click, click, click]});
    let observation = driver.complete(&action).await?;
    let joined = "1:clicked #counter-btn | 2:clicked #counter-btn | 3:clicked #counter-btn";
    check(
        observation.text == format!("Hasil aksi batch: {joined}"),
        &format!("got {:?}", observation.text),
    )
}

async fn wait_selector(webview: &Webview, driver: &mut ExecutorDriver) -> Result<(), String> {
    eval(webview, RESET_JS).await?;
    eval(webview, REVEAL_LATE_JS).await?;
    let action = json!({"action": "wait_selector", "selector": "#late", "ms": 3000});
    let observation = driver.complete(&action).await?;
    check(
        observation.text == "Hasil aksi wait_selector: found",
        &format!("got {:?}", observation.text),
    )
}

async fn navigation_during_click(
    webview: &Webview,
    driver: &mut ExecutorDriver,
) -> Result<(), String> {
    eval(webview, RESET_JS).await?;
    let action = json!({"action": "click", "selector": "#away-link"});
    let observation = driver.complete(&action).await?;
    check(
        observation.text.starts_with("Hasil aksi click: "),
        &format!("got {:?}", observation.text),
    )
}
