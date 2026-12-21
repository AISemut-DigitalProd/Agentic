use agentic_core::tools::tool_call_to_action;
use serde_json::{Value, json};
use tauri::Webview;

use super::action_cases::check;
use super::executor_driver::ExecutorDriver;
use crate::bridge::eval;

pub(super) const RESET_JS: &str = "window.resetFixture()";

pub(super) type EffectCase = (&'static str, Value, &'static str, &'static str);

pub(super) fn effect_cases() -> Vec<EffectCase> {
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

pub(super) async fn effect_case(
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
