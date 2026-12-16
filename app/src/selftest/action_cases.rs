use std::time::Duration;

use serde_json::{Value, json};
use tauri::{AppHandle, Webview};

use super::action_specs::{ActionSpec, action_specs};
use super::{Report, wait_until_loaded};
use crate::bridge::{JS_ACTIONS, action_js, eval, eval_async};
use crate::tabs::{active_webview, open_tab};

pub const ACTIONS_FIXTURE_URL: &str = "tauri://localhost/selftest/actions.html";
const MODES: [&str; 3] = ["off", "on_action", "always"];
const ACTION_LIMIT: Duration = Duration::from_secs(16);
const FADE_WAIT: Duration = Duration::from_millis(2700);
const HOST_ABSENT_JS: &str = "document.querySelector('#__agentic_pointer_host')===null";
const POINTER_PRESENT_JS: &str = "window.pointerElement()!==null";
const OPACITY_JS: &str =
    "(function(){var p=window.pointerElement();return p?p.style.opacity:null;})()";
const TRANSITION_JS: &str = "window.pointerElement().style.transition";
const REDUCE_MOTION_JS: &str = "window.nativeMatchMedia=window.matchMedia;window.matchMedia=function(){return {matches:true};};true";
const RESTORE_MOTION_JS: &str = "window.matchMedia=window.nativeMatchMedia;true";
const VIEWPORT_JS: &str = "innerWidth+'x'+innerHeight";
const BATCH_RESULT: &str =
    "1:clicked #counter-btn | 2:clicked #counter-btn | 3:clicked #counter-btn";

pub async fn run(app: &AppHandle, report: &mut Report) {
    let webview = match open_actions_fixture(app).await {
        Ok(webview) => webview,
        Err(error) => return report.record("actions_setup", Err(error)),
    };
    let specs = action_specs();
    let covered = JS_ACTIONS
        .iter()
        .all(|a| specs.iter().any(|s| s.name == *a));
    report.record(
        "actions_cover_every_js_action",
        check(covered, "missing spec"),
    );
    for mode in MODES {
        for spec in &specs {
            let name = format!("action_{}_{mode}", spec.name);
            report.record(&name, run_spec(&webview, spec, mode).await);
        }
        report.record(&format!("pointer_fade_{mode}"), fade(&webview, mode).await);
    }
    report.record("pointer_reduced_motion", reduced_motion(&webview).await);
}

pub async fn open_actions_fixture(app: &AppHandle) -> Result<Webview, String> {
    open_tab(app, ACTIONS_FIXTURE_URL).map_err(|e| e.to_string())?;
    let webview = active_webview(app).ok_or("actions tab missing")?;
    wait_until_loaded(&webview, ACTIONS_FIXTURE_URL).await?;
    Ok(webview)
}

pub async fn run_action(webview: &Webview, action: &Value, mode: &str) -> Result<Value, String> {
    eval_async(webview, &action_js(action, mode), ACTION_LIMIT).await
}

async fn run_spec(webview: &Webview, spec: &ActionSpec, mode: &str) -> Result<(), String> {
    eval(webview, "window.resetFixture()").await?;
    let result = run_action(webview, &spec.action, mode).await?;
    expect_result(spec.name, &result)?;
    let effect = eval(webview, spec.effect).await?;
    let viewport = eval(webview, VIEWPORT_JS).await?;
    check(
        effect == json!(true),
        &format!("effect missing, result {result}, viewport {viewport}"),
    )?;
    let probe = if mode == "off" {
        HOST_ABSENT_JS
    } else {
        POINTER_PRESENT_JS
    };
    let pointer = eval(webview, probe).await?;
    check(pointer == json!(true), "pointer state wrong")
}

fn expect_result(name: &str, result: &Value) -> Result<(), String> {
    match name {
        "batch" => check(
            *result == json!(BATCH_RESULT),
            &format!("batch gave {result}"),
        ),
        "eval_js" => check(*result == json!("2"), &format!("eval_js gave {result}")),
        _ => check(result.is_string(), &format!("result {result}")),
    }
}

async fn fade(webview: &Webview, mode: &str) -> Result<(), String> {
    eval(webview, "window.resetFixture()").await?;
    run_action(
        webview,
        &json!({"action": "hover", "selector": "#menu"}),
        mode,
    )
    .await?;
    tokio::time::sleep(FADE_WAIT).await;
    let opacity = eval(webview, OPACITY_JS).await?;
    let expected = match mode {
        "off" => Value::Null,
        "always" => json!("1"),
        _ => json!("0"),
    };
    check(opacity == expected, &format!("opacity {opacity}"))
}

async fn reduced_motion(webview: &Webview) -> Result<(), String> {
    eval(webview, "window.resetFixture()").await?;
    eval(webview, REDUCE_MOTION_JS).await?;
    let ran = run_action(
        webview,
        &json!({"action": "hover", "selector": "#menu"}),
        "on_action",
    )
    .await;
    let transition = eval(webview, TRANSITION_JS).await;
    eval(webview, RESTORE_MOTION_JS).await?;
    ran?;
    let transition = transition?;
    check(
        transition.as_str().is_some_and(|t| t.starts_with("none")),
        &format!("transition {transition}"),
    )
}

pub fn check(condition: bool, detail: &str) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(detail.to_string())
    }
}
