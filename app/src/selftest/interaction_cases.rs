use agentic_core::tools::tool_call_to_action;
use serde_json::{Value, json};
use tauri::{AppHandle, Webview};

use super::Report;
use super::action_cases::{check, open_actions_fixture};
use super::executor_driver::ExecutorDriver;
use crate::bridge::{CONTEXT_JS, eval};

const RESET_JS: &str = "window.resetFixture()";
const COUNTER_LABEL: &str = "Add one";
const REVEAL_LATE_JS: &str = "window.revealLater(500)";

pub async fn run(app: &AppHandle, report: &mut Report) {
    let webview = match open_actions_fixture(app).await {
        Ok(webview) => webview,
        Err(error) => return report.record("interaction_setup", Err(error)),
    };
    let mut driver = ExecutorDriver::new(app);
    report.record("c03_click_ref", click_ref(&webview, &mut driver).await);
    for (name, action, effect, expected) in effect_cases() {
        let result = effect_case(&webview, &mut driver, &action, effect, expected).await;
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

type EffectCase = (&'static str, Value, &'static str, &'static str);

fn effect_cases() -> Vec<EffectCase> {
    vec![
        (
            "c04_type_input",
            json!({"action": "type", "selector": "#text-input", "text": "halo"}),
            "document.getElementById('text-input').value==='halo'",
            "typed",
        ),
        (
            "c04_type_contenteditable",
            json!({"action": "type", "selector": "#editable", "text": "halo"}),
            "document.getElementById('editable').textContent==='halo'",
            "typed into contenteditable",
        ),
        (
            "c05_hover",
            json!({"action": "hover", "selector": "#menu"}),
            "document.getElementById('menu').classList.contains('open')",
            "hovered #menu",
        ),
        (
            "c06_drag",
            json!({"action": "drag", "selector": "#box-a", "to_x": 325, "to_y": 35}),
            "window.dragLog.down==='box-a'&&window.dragLog.up==='box-b'",
            "dragged (225,35) -> (325,35)",
        ),
        (
            "c07_scroll",
            json!({"action": "scroll", "dy": 700}),
            "Math.round(window.scrollY)===700",
            "scrolled 700",
        ),
        (
            "c08_select",
            json!({"action": "select", "selector": "#color", "text": "blue"}),
            "document.getElementById('color').value==='blue'",
            "typed",
        ),
        (
            "c08_check",
            json!({"action": "check", "selector": "#agree"}),
            "document.getElementById('agree').checked",
            "checked",
        ),
        (
            "c09_press_enter",
            json!({"action": "press", "selector": "#key-input", "key": "Enter"}),
            "window.keyLog.indexOf('Enter')>=0",
            "shortcut Enter",
        ),
        (
            "c09_shortcut_ctrl_a",
            json!({"action": "shortcut", "selector": "#key-input", "keys": "ctrl+a"}),
            "window.keyLog.indexOf('ctrl+a')>=0",
            "shortcut ctrl+a",
        ),
        (
            "c09_direct_escape",
            tool_call_to_action("escape", &json!({"selector": "#key-input"})),
            "window.keyLog.indexOf('Escape')>=0",
            "shortcut Escape",
        ),
        (
            "click_xy_canvas",
            json!({"action": "click_xy", "x": 250, "y": 150}),
            "JSON.stringify(window.canvasClicks)==='[[50,50]]'",
            "clicked (250,150) on <canvas>",
        ),
        (
            "eval_js_returns_value",
            json!({"action": "eval_js", "code": "return 1+1"}),
            "true",
            "2",
        ),
    ]
}

async fn effect_case(
    webview: &Webview,
    driver: &mut ExecutorDriver,
    action: &Value,
    effect: &str,
    expected: &str,
) -> Result<(), String> {
    eval(webview, RESET_JS).await?;
    let observation = driver.complete(action).await?;
    let name = action["action"].as_str().unwrap_or_default();
    let wanted = format!("Hasil aksi {name}: {expected}");
    check(
        observation.text == wanted,
        &format!("got {:?}", observation.text),
    )?;
    check(observation.failure.is_none(), "marked failed")?;
    check(
        eval(webview, effect).await? == json!(true),
        "effect missing",
    )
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
