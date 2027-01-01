use agentic_core::tools::tool_call_to_action;
use serde_json::{Value, json};
use tauri::Webview;

use super::action_cases::{CANVAS_CENTER_CLICK_JS, check, fixture_center, fixture_drag};
use super::executor_driver::ExecutorDriver;
use crate::bridge::eval;

pub(super) const RESET_JS: &str = "window.resetFixture()";

pub(super) type EffectCase = (&'static str, Value, &'static str, String);

pub(super) async fn effect_cases(webview: &Webview) -> Result<Vec<EffectCase>, String> {
    eval(webview, RESET_JS).await?;
    let (pad_x, pad_y) = fixture_center(webview, "pad").await?;
    let (drag, dragged) = fixture_drag(webview).await?;
    Ok(vec![
        (
            "c04_type_input",
            json!({"action": "type", "selector": "#text-input", "text": "halo"}),
            "document.getElementById('text-input').value==='halo'",
            "typed".into(),
        ),
        (
            "c04_type_contenteditable",
            json!({"action": "type", "selector": "#editable", "text": "halo"}),
            "document.getElementById('editable').textContent==='halo'",
            "typed into contenteditable".into(),
        ),
        (
            "c05_hover",
            json!({"action": "hover", "selector": "#menu"}),
            "document.getElementById('menu').classList.contains('open')",
            "hovered #menu".into(),
        ),
        (
            "c06_drag",
            drag,
            "window.dragLog.down==='box-a'&&window.dragLog.up==='box-b'",
            dragged,
        ),
        (
            "c07_scroll",
            json!({"action": "scroll", "dy": 700}),
            "Math.round(window.scrollY)===700",
            "scrolled 700".into(),
        ),
        (
            "c08_select",
            json!({"action": "select", "selector": "#color", "text": "blue"}),
            "document.getElementById('color').value==='blue'",
            "typed".into(),
        ),
        (
            "c08_check",
            json!({"action": "check", "selector": "#agree"}),
            "document.getElementById('agree').checked",
            "checked".into(),
        ),
        (
            "c09_press_enter",
            json!({"action": "press", "selector": "#key-input", "key": "Enter"}),
            "window.keyLog.indexOf('Enter')>=0",
            "shortcut Enter".into(),
        ),
        (
            "c09_shortcut_ctrl_a",
            json!({"action": "shortcut", "selector": "#key-input", "keys": "ctrl+a"}),
            "window.keyLog.indexOf('ctrl+a')>=0",
            "shortcut ctrl+a".into(),
        ),
        (
            "c09_direct_escape",
            tool_call_to_action("escape", &json!({"selector": "#key-input"})),
            "window.keyLog.indexOf('Escape')>=0",
            "shortcut Escape".into(),
        ),
        (
            "click_xy_canvas",
            json!({"action": "click_xy", "x": pad_x, "y": pad_y}),
            CANVAS_CENTER_CLICK_JS,
            format!("clicked ({pad_x},{pad_y}) on <canvas>"),
        ),
        (
            "eval_js_returns_value",
            json!({"action": "eval_js", "code": "return 1+1"}),
            "true",
            "2".into(),
        ),
    ])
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
