use std::time::Duration;

use serde_json::{Value, json};
use tauri::{AppHandle, Webview};

use super::action_specs::{ActionSpec, action_specs};
use super::http_fixture::actions_fixture_url;
use super::{Report, open_pinned_tab, wait_until_loaded};
use crate::bridge::{JS_ACTIONS, action_js, eval, eval_async};
use crate::tabs::active_webview;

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
pub(super) const CANVAS_CENTER_CLICK_JS: &str = "window.canvasClicks.length === 1 && window.canvasClicks[0].every(n => Math.abs(n - 50) <= 1)";

pub async fn run(app: &AppHandle, report: &mut Report) {
    let webview = match open_actions_fixture(app).await {
        Ok(webview) => webview,
        Err(error) => return report.record("actions_setup", Err(error)),
    };
    let pad = match fixture_center(&webview, "pad").await {
        Ok(point) => point,
        Err(error) => return report.record("actions_setup", Err(error)),
    };
    let (drag, _) = match fixture_drag(&webview).await {
        Ok(drag) => drag,
        Err(error) => return report.record("actions_setup", Err(error)),
    };
    let specs = action_specs(pad, drag);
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
    let url = actions_fixture_url()?;
    open_pinned_tab(app, &url)?;
    let webview = active_webview(app).ok_or("actions tab missing")?;
    wait_until_loaded(&webview, &url).await?;
    Ok(webview)
}

pub(super) async fn fixture_center(webview: &Webview, id: &str) -> Result<(i64, i64), String> {
    let id_arg = json!(id);
    let js = format!(
        "(() => {{
            const rect = document.getElementById({id_arg}).getBoundingClientRect();
            return [Math.round(rect.left + rect.width / 2), Math.round(rect.top + rect.height / 2)];
        }})()"
    );
    serde_json::from_value(eval(webview, &js).await?)
        .map_err(|error| format!("invalid center for {id}: {error}"))
}

pub(super) async fn fixture_drag(webview: &Webview) -> Result<(Value, String), String> {
    eval(
        webview,
        "document.getElementById('box-a').scrollIntoView({block: 'center'}); true",
    )
    .await?;
    let (from_x, from_y) = fixture_center(webview, "box-a").await?;
    let (to_x, to_y) = fixture_center(webview, "box-b").await?;
    Ok((
        json!({"action": "drag", "selector": "#box-a", "to_x": to_x, "to_y": to_y}),
        format!("dragged ({from_x},{from_y}) -> ({to_x},{to_y})"),
    ))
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
