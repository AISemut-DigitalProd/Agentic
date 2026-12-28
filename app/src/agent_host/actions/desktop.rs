use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, Instant};

use agentic_core::agent::{ActionOutcome, Observation};
use agentic_linux::desktop::{DesktopControl, UNKNOWN_KEY_HINT, key_keysym};
use serde_json::Value;
use tauri::Manager;

use super::completion::send_when_ready;
use crate::agent_host::PageExecutor;
use crate::agent_host::panel_ui::emit_log;
use crate::state::AppState;

const MOVE_SETTLE: Duration = Duration::from_millis(250);
const CLICK_SETTLE: Duration = Duration::from_millis(700);
const TYPE_SETTLE: Duration = Duration::from_millis(500);
const KEY_SETTLE: Duration = Duration::from_millis(400);
const SCROLL_SETTLE: Duration = Duration::from_millis(350);
const TYPE_WITHOUT_TEXT: &str = "desktop_type without text";
const CLIPBOARD_REJECTED_LOG: &str = "◉ desktop_type (clipboard rejected, typed key by key)";

pub fn desktop_move(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let (x, y) = point(action);
    let desktop = control(executor);
    let summary = format!("desktop_move ({x:.0},{y:.0})");
    run(executor, summary, MOVE_SETTLE, async move {
        desktop.move_to(x, y).await
    })
}

pub fn desktop_click(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let (x, y) = point(action);
    let double = action["double"].as_bool().unwrap_or(false);
    let desktop = control(executor);
    let summary = format!("desktop_click ({x:.0},{y:.0}) double={double}");
    run(executor, summary, CLICK_SETTLE, async move {
        desktop.click(x, y, double).await
    })
}

pub fn desktop_type(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let text = action["text"].as_str().unwrap_or_default().to_string();
    if text.is_empty() {
        executor.log(TYPE_WITHOUT_TEXT);
        return ActionOutcome::Continue {
            observation: TYPE_WITHOUT_TEXT.into(),
        };
    }
    let restore = action["restore_clipboard"].as_bool().unwrap_or(true);
    let desktop = control(executor);
    let app = executor.app.clone();
    let summary = format!("desktop_type {} chars", text.chars().count());
    run(executor, summary, TYPE_SETTLE, async move {
        let pasted = desktop.paste_text(&text, restore).await?;
        if !pasted {
            emit_log(&app, CLIPBOARD_REJECTED_LOG);
        }
        Ok(())
    })
}

pub fn desktop_key(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let key = action["key"]
        .as_str()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let mods: Vec<String> = action["mods"]
        .as_array()
        .map(|mods| {
            mods.iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();
    let Some(keysym) = key_keysym(&key) else {
        executor.log(&format!("◉ desktop_key: unknown key '{key}'"));
        return ActionOutcome::Continue {
            observation: format!("desktop_key: unknown key '{key}'. {UNKNOWN_KEY_HINT}"),
        };
    };
    let desktop = control(executor);
    let summary = format!("desktop_key {key} mods={}", mods.len());
    run(executor, summary, KEY_SETTLE, async move {
        desktop.key(keysym, &mods).await
    })
}

pub fn desktop_scroll(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let dy = action["dy"].as_i64().unwrap_or(0) as i32;
    let desktop = control(executor);
    run(
        executor,
        format!("desktop_scroll dy={dy}"),
        SCROLL_SETTLE,
        async move { desktop.scroll(dy).await },
    )
}

pub(super) fn control(executor: &PageExecutor) -> Arc<DesktopControl> {
    executor.app.state::<AppState>().desktop.clone()
}

fn point(action: &Value) -> (f64, f64) {
    (
        action["x"].as_f64().unwrap_or(0.0),
        action["y"].as_f64().unwrap_or(0.0),
    )
}

pub(super) fn run<F>(
    executor: &PageExecutor,
    summary: String,
    settle: Duration,
    work: F,
) -> ActionOutcome
where
    F: Future<Output = Result<(), String>> + Send + 'static,
{
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let text = match work.await {
            Ok(()) => {
                emit_log(&app, &format!("◉ {summary}"));
                tokio::time::sleep(settle).await;
                format!("ok: {summary}")
            }
            Err(error) => {
                emit_log(&app, &format!("◉ {summary} failed"));
                format!("Error: {error}")
            }
        };
        Observation::new(text, Instant::now())
    });
    ActionOutcome::Async
}
