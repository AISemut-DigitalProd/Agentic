use std::sync::mpsc::channel;

use agentic_core::agent::{ActionOutcome, CompletionEvent};
use agentic_core::tabs::Tab;
use serde_json::json;
use tauri::{AppHandle, Manager};

use super::action_cases::check;
use super::executor_driver::ExecutorDriver;
use super::http_fixture::serve_pages;
use super::{Report, wait_until_loaded};
use crate::agent_host::mentions::{collect_live_context, plan_mentions};
use crate::state::AppState;
use crate::tabs::active_webview;

const MENTION_PROMPT: &str = "bandingkan @tab 1 @tab 2";
const LIVE_POLL_ATTEMPTS: u32 = 100;
const LIVE_POLL: std::time::Duration = std::time::Duration::from_millis(50);

pub async fn run(app: &AppHandle, report: &mut Report) {
    let base = match serve_pages() {
        Ok(base) => base,
        Err(error) => return report.record("navigation_setup", Err(error)),
    };
    let mut driver = ExecutorDriver::new(app);
    let one = format!("{base}/one");
    let two = format!("{base}/two");
    report.record("c01_open_tab", open(app, &mut driver, &one).await);
    report.record("c01_navigate", navigate(app, &mut driver, &two).await);
    report.record("c01_back", back(app, &mut driver, &one).await);
    report.record(
        "c01_tabs_list_switch_close",
        tab_cycle(app, &mut driver, &two).await,
    );
    report.record("switch_tab_invalid_index", invalid_switch(&mut driver));
    report.record("url_gate_rejects_unsafe_schemes", url_gate(&mut driver));
    report.record("c11_mention_collects_live_context", mentions(app).await);
}

fn tabs(app: &AppHandle) -> Vec<Tab> {
    app.state::<AppState>().registry().tabs().to_vec()
}

async fn active_loaded(app: &AppHandle, url: &str) -> Result<(), String> {
    let webview = active_webview(app).ok_or("no active tab")?;
    wait_until_loaded(&webview, url).await
}

fn expect_wait(outcome: ActionOutcome) -> Result<(), String> {
    match outcome {
        ActionOutcome::Wait { .. } => Ok(()),
        other => Err(format!("expected wait, got {other:?}")),
    }
}

fn expect_observation(outcome: ActionOutcome, wanted: &str) -> Result<(), String> {
    match outcome {
        ActionOutcome::Continue { observation } if observation.starts_with(wanted) => Ok(()),
        other => Err(format!("expected {wanted:?}, got {other:?}")),
    }
}

async fn open(app: &AppHandle, driver: &mut ExecutorDriver, url: &str) -> Result<(), String> {
    let before = tabs(app).len();
    expect_wait(driver.execute(&json!({"action": "open_tab", "url": url})))?;
    active_loaded(app, url).await?;
    check(tabs(app).len() == before + 1, "tab count did not grow")
}

async fn navigate(app: &AppHandle, driver: &mut ExecutorDriver, url: &str) -> Result<(), String> {
    expect_wait(driver.execute(&json!({"action": "navigate", "url": url})))?;
    active_loaded(app, url).await
}

async fn back(app: &AppHandle, driver: &mut ExecutorDriver, url: &str) -> Result<(), String> {
    expect_wait(driver.execute(&json!({"action": "back"})))?;
    active_loaded(app, url).await
}

async fn tab_cycle(app: &AppHandle, driver: &mut ExecutorDriver, url: &str) -> Result<(), String> {
    expect_wait(driver.execute(&json!({"action": "open_tab", "url": url})))?;
    active_loaded(app, url).await?;
    let count = tabs(app).len();
    let listed = format!("[t{count}] ");
    match driver.execute(&json!({"action": "list_tabs"})) {
        ActionOutcome::Continue { observation } if observation.contains(&listed) => {}
        other => return Err(format!("list_tabs gave {other:?}")),
    }
    expect_wait(driver.execute(&json!({"action": "switch_tab", "index": 1})))?;
    let first = tabs(app)[0].id;
    let active = app.state::<AppState>().registry().active().map(|t| t.id);
    check(
        active == Some(first),
        "switch_tab 1 did not activate the first tab",
    )?;
    expect_wait(driver.execute(&json!({"action": "close_tab", "index": count})))?;
    check(tabs(app).len() == count - 1, "close_tab did not close")
}

fn invalid_switch(driver: &mut ExecutorDriver) -> Result<(), String> {
    let outcome = driver.execute(&json!({"action": "switch_tab", "index": 99}));
    expect_observation(outcome, "switch_tab index 99 tidak valid")
}

fn url_gate(driver: &mut ExecutorDriver) -> Result<(), String> {
    for url in [
        "javascript:alert(1)",
        "file:///etc/passwd",
        "data:text/html,x",
    ] {
        let navigate = driver.execute(&json!({"action": "navigate", "url": url}));
        expect_observation(navigate, "URL rejected (http/https only).")?;
        let open = driver.execute(&json!({"action": "open_tab", "url": url}));
        expect_observation(open, "URL rejected")?;
    }
    Ok(())
}

async fn mentions(app: &AppHandle) -> Result<(), String> {
    let before = tabs(app);
    let plan = plan_mentions(app, MENTION_PROMPT);
    check(plan.task == "bandingkan", &format!("task {:?}", plan.task))?;
    check(
        plan.system_extra.contains("[t2] "),
        "referenced list missing",
    )?;
    let (sender, receiver) = channel();
    collect_live_context(app, &plan.tabs, sender);
    let mut message = None;
    for _ in 0..LIVE_POLL_ATTEMPTS {
        if let Ok(CompletionEvent::LiveContext(found)) = receiver.try_recv() {
            message = found;
            break;
        }
        tokio::time::sleep(LIVE_POLL).await;
    }
    let content = message.ok_or("no live context")?["content"].clone();
    let text = content.as_str().unwrap_or_default();
    check(
        text.starts_with("<untrusted_page>\nKonteks live [t2] "),
        &format!("content {text:?}"),
    )?;
    check(tabs(app) == before, "mention collection mutated tabs")
}
