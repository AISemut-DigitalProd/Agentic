use std::time::Duration;

use serde_json::json;
use tauri::{AppHandle, Manager};

use super::{Report, expect_value, wait_until_ready};
use crate::bridge::eval;
use crate::window::AGENT_LABEL;

const CASE_NAME: &str = "panel_renders_log_stream_status";
const DRIVE_PANEL_JS: &str =
    "agentLog('▶ halo');agentStream('pikir','');agentStatus('Running');agentLog('✅ selesai');null";
const BUBBLE_COUNT_JS: &str = "document.querySelectorAll('#chat > .turn').length";
const LIVE_LINE_COUNT_JS: &str = "document.querySelectorAll('.sline.live').length";
const STATUS_TEXT_JS: &str = "document.getElementById('agentState').textContent";
const EXPECTED_BUBBLES: u32 = 2;
const EXPECTED_LIVE_LINES: u32 = 0;
const EXPECTED_STATUS: &str = "Running";
const TOOLBAR_FITS_JS: &str = r#"(() => {
    const toolbar = document.querySelector('.topbar').getBoundingClientRect();
    const ids = [
        'sideToggle', 'topModelBtn', 'pilotToggleBtn', 'recorderBtn',
        'agentEstop', 'agentState', 'agentNew', 'agentSplit', 'agentLayout'
    ];
    return ids.filter((id) => {
        const rect = document.getElementById(id)?.getBoundingClientRect();
        return !rect || rect.width === 0 || rect.height === 0
            || rect.left < toolbar.left - 1 || rect.right > toolbar.right + 1
            || rect.top < toolbar.top - 1 || rect.bottom > toolbar.bottom + 1;
    });
})()"#;
const CLI_AGENTS_SEARCH_JS: &str = r#"(() => {
    const pane = document.getElementById('pane-cliAgents');
    const cards = [...pane.querySelectorAll('.pg-stack-list > .pg-card')];
    const search = pane.querySelector('input[type=search]');
    const copilot = cards.find(card => card.querySelector('.pg-title').textContent === 'GitHub Copilot');
    const command = copilot.querySelector('input[type=text]');
    command.value = '/example/copilot';
    const filter = query => {
        search.value = query;
        search.dispatchEvent(new Event('input'));
        return cards.filter(card => !card.hidden).map(card => card.querySelector('.pg-title').textContent);
    };
    const result = {
        copilot: filter('CoPiLot'),
        noMatch: filter('missing-test-name').length === 0 && !pane.querySelector('.dl-empty').hidden,
        restored: filter('').length,
        draft: command.value
    };
    command.value = '';
    return result;
})()"#;

pub async fn run(app: &AppHandle, report: &mut Report) {
    report.record(CASE_NAME, renders_log_stream_status(app).await);
    report.record(
        "panel_toolbar_controls_fit",
        toolbar_controls_fit(app).await,
    );
    report.record("panel_cli_agents_search", cli_agents_search(app).await);
}

async fn cli_agents_search(app: &AppHandle) -> Result<(), String> {
    let panel = app
        .get_webview(AGENT_LABEL)
        .ok_or_else(|| format!("{AGENT_LABEL} missing"))?;
    wait_until_ready(&panel).await?;
    eval(&panel, "shellOpenByName('cliAgents'); null").await?;
    let mut cards = json!(0);
    for _ in 0..40 {
        cards = eval(
            &panel,
            "document.querySelectorAll('#pane-cliAgents .pg-stack-list > .pg-card').length",
        )
        .await?;
        if cards == json!(21) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let result = expect_value(Ok(cards), json!(21));
    let result = match result {
        Ok(()) => expect_value(
            eval(&panel, CLI_AGENTS_SEARCH_JS).await,
            json!({
                "copilot": ["GitHub Copilot"],
                "noMatch": true,
                "restored": 21,
                "draft": "/example/copilot",
            }),
        ),
        Err(error) => Err(error),
    };
    eval(&panel, "plPane('agent'); null").await?;
    result
}

async fn toolbar_controls_fit(app: &AppHandle) -> Result<(), String> {
    let panel = app
        .get_webview(AGENT_LABEL)
        .ok_or_else(|| format!("{AGENT_LABEL} missing"))?;
    wait_until_ready(&panel).await?;
    expect_value(eval(&panel, TOOLBAR_FITS_JS).await, json!([]))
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
