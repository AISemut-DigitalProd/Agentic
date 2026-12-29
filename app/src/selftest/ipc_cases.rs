use std::time::Duration;

use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Webview};

use super::{Report, wait_until_ready};
use crate::bridge::eval;
use crate::state::AppState;
use crate::window::{AGENT_LABEL, TAB_STRIP_LABEL};

const PROBE_POLL_INTERVAL: Duration = Duration::from_millis(50);
const PROBE_POLL_ATTEMPTS: u32 = 100;
const PROBE_READ_JS: &str =
    "window.__agenticProbe === undefined ? null : JSON.stringify(window.__agenticProbe)";

pub async fn run(app: &AppHandle, report: &mut Report) {
    report.record("ipc_tab_list_from_tabstrip", tab_list_from_strip(app).await);
    report.record("ipc_agent_op_from_panel", agent_op_from_panel(app).await);
}

async fn tab_list_from_strip(app: &AppHandle) -> Result<(), String> {
    let strip = shell_webview(app, TAB_STRIP_LABEL).await?;
    let session = invoke(&strip, "invoke('tab_list')").await?;
    let expected = app.state::<AppState>().registry().tabs().len();
    let listed = session["tabs"].as_array().map(Vec::len);
    if listed != Some(expected) {
        return Err(format!("tab_list returned {session}"));
    }
    let rendered = eval(&strip, "document.querySelectorAll('.tab').length").await?;
    if rendered != json!(expected) {
        return Err(format!(
            "strip renders {rendered} tabs, registry has {expected}"
        ));
    }
    Ok(())
}

async fn agent_op_from_panel(app: &AppHandle) -> Result<(), String> {
    let panel = shell_webview(app, AGENT_LABEL).await?;
    let reply = invoke(&panel, "invoke('agent_op', {payload: {op: 'agentReady'}})").await?;
    if reply.is_null() {
        Ok(())
    } else {
        Err(format!("agent_op returned {reply}"))
    }
}

async fn shell_webview(app: &AppHandle, label: &str) -> Result<Webview, String> {
    let webview = app
        .get_webview(label)
        .ok_or_else(|| format!("{label} missing"))?;
    wait_until_ready(&webview).await?;
    Ok(webview)
}

pub(super) async fn invoke(webview: &Webview, call: &str) -> Result<Value, String> {
    let start = format!(
        "window.__agenticProbe=undefined;window.__TAURI__.core.{call}.then(r=>window.__agenticProbe={{ok:r===undefined?null:r}},e=>window.__agenticProbe={{err:String(e)}});null"
    );
    eval(webview, &start).await?;
    for _ in 0..PROBE_POLL_ATTEMPTS {
        if let Value::String(text) = eval(webview, PROBE_READ_JS).await? {
            let probe: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            return match probe.get("err") {
                Some(error) => Err(format!("invoke failed: {error}")),
                None => Ok(probe["ok"].clone()),
            };
        }
        tokio::time::sleep(PROBE_POLL_INTERVAL).await;
    }
    Err("invoke never settled".into())
}
