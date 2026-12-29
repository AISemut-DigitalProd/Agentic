use std::time::Duration;

use agentic_core::agent::AgentUi;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Webview};

use super::action_cases::check;
use super::ipc_cases::invoke;
use super::{Report, wait_until_loaded, wait_until_ready};
use crate::agent_host::PanelUi;
use crate::bridge::eval;
use crate::state::AppState;
use crate::tabs::{active_webview, close_tab, open_tab, tab_id_of};
use crate::window::AGENT_LABEL;

const ARTIFACT_FILE: &str = "selftest-card.html";
const ARTIFACT_URL: &str = "agentic-artifact://localhost/selftest-card.html";
const ARTIFACT_HTML: &str = "<!doctype html><html><body><h1 id=\"t\">Render OK</h1></body></html>";
const CARD_ID: &str = "out-selftest-card";
const SETTLE: Duration = Duration::from_millis(800);
const CARD_JS: &str = "(() => { const c = [...document.querySelectorAll('.ag-out-card')].find(c => c.dataset.outId === 'out-selftest-card'); if (!c) return 'no card'; const f = document.getElementById('cxOutputFrame'); window.__outLoaded = false; f.onload = () => { window.__outLoaded = true; }; c.querySelector('.ag-out-fullbtn').click(); return Boolean(c.querySelector('.ag-out-iframe')); })()";
const PANE_JS: &str = "JSON.stringify([!document.getElementById('cxOutputPane').hidden, document.querySelector('.app').classList.contains('with-output'), document.getElementById('cxOutputFrame').dataset.url, window.__outLoaded, document.getElementById('cxOutputFrame').contentDocument === null, document.getElementById('agentLayout').textContent])";
const RESTORE_JS: &str = "agentCloseOutputPane(); setPanelLayout('side'); true";
const RENDERED_TEXT_JS: &str = "document.getElementById('t').textContent";
const REJECTED_INVOKE_PREFIX: &str = "invoke failed";

pub async fn run(app: &AppHandle, report: &mut Report) {
    report.record(
        "render_card_opens_in_right_output_pane",
        card_in_pane(app).await,
    );
    report.record(
        "artifact_scheme_serves_rendered_html",
        scheme_serves(app).await,
    );
    report.record(
        "artifact_tab_cannot_invoke_app_commands",
        artifact_tab_denied(app).await,
    );
}

async fn card_in_pane(app: &AppHandle) -> Result<(), String> {
    let artifacts = app.state::<AppState>().paths.artifacts_dir();
    std::fs::create_dir_all(&artifacts).map_err(|e| e.to_string())?;
    std::fs::write(artifacts.join(ARTIFACT_FILE), ARTIFACT_HTML).map_err(|e| e.to_string())?;
    let panel = app.get_webview(AGENT_LABEL).ok_or("agent panel missing")?;
    wait_until_ready(&panel).await?;
    PanelUi::new(app.clone()).output(&json!({
        "id": CARD_ID, "title": "Self Test Card", "kind": "html", "url": ARTIFACT_URL,
        "path": "", "summary": "Rendered by the self-test", "slug": "selftest-card", "revision": 1
    }));
    tokio::time::sleep(SETTLE).await;
    let card = eval(&panel, CARD_JS).await?;
    check(
        card == json!(true),
        &format!("card with mini preview: {card}"),
    )?;
    tokio::time::sleep(SETTLE).await;
    let pane = parse(eval(&panel, PANE_JS).await?)?;
    eval(&panel, RESTORE_JS).await?;
    let expected = json!([true, true, ARTIFACT_URL, true, true, "Side"]);
    check(pane == expected, &format!("pane state {pane}"))
}

async fn scheme_serves(app: &AppHandle) -> Result<(), String> {
    let id = open_tab(app, ARTIFACT_URL).map_err(|e| e.to_string())?;
    let result = rendered_text(app).await;
    close_tab(app, id).map_err(|e| e.to_string())?;
    let text = result?;
    check(text == json!("Render OK"), &format!("rendered {text}"))
}

async fn artifact_tab_denied(app: &AppHandle) -> Result<(), String> {
    let id = open_tab(app, ARTIFACT_URL).map_err(|e| e.to_string())?;
    let result = foreign_tab_list(app).await;
    close_tab(app, id).map_err(|e| e.to_string())?;
    match result {
        Ok(reply) => Err(format!("artifact tab listed tabs: {reply}")),
        Err(error) if error.starts_with(REJECTED_INVOKE_PREFIX) => Ok(()),
        Err(error) => Err(error),
    }
}

async fn foreign_tab_list(app: &AppHandle) -> Result<Value, String> {
    let webview: Webview = active_webview(app).ok_or("no active tab")?;
    wait_until_loaded(&webview, ARTIFACT_URL).await?;
    invoke(&webview, "invoke('tab_list')").await
}

async fn rendered_text(app: &AppHandle) -> Result<Value, String> {
    let webview: Webview = active_webview(app).ok_or("no active tab")?;
    tab_id_of(webview.label()).ok_or("bad tab")?;
    wait_until_loaded(&webview, ARTIFACT_URL).await?;
    eval(&webview, RENDERED_TEXT_JS).await
}

fn parse(value: Value) -> Result<Value, String> {
    let text = value.as_str().ok_or("pane state is not text")?;
    serde_json::from_str(text).map_err(|e| e.to_string())
}
