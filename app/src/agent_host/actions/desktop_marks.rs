use std::time::{Duration, Instant};

use agentic_core::agent::{ActionOutcome, Observation};
use agentic_core::marks::{MARK_KEY, SNAPSHOT_KEY};
use agentic_linux::desktop::snapshot_report;
use serde_json::Value;

use super::completion::send_when_ready;
use super::desktop::{control, run};
use super::screen::screen_target;
use crate::agent_host::PageExecutor;
use crate::agent_host::panel_ui::emit_log;

const SNAPSHOT_PREFIX: &str = "marks";
const CLICK_MARK_SETTLE: Duration = Duration::from_millis(700);
const TYPE_MARK_SETTLE: Duration = Duration::from_millis(600);
const MARK_REQUIRED: &str = "desktop mark actions need an integer mark from desktop_snapshot";
const TYPE_WITHOUT_TEXT: &str = "desktop_type_mark without text";

struct MarkTarget {
    number: usize,
    snapshot: Option<u64>,
}

fn mark_target(action: &Value) -> Option<MarkTarget> {
    let number = action[MARK_KEY].as_u64()?;
    Some(MarkTarget {
        number: usize::try_from(number).ok()?,
        snapshot: action[SNAPSHOT_KEY].as_u64(),
    })
}

fn rejected(message: &str) -> ActionOutcome {
    ActionOutcome::Continue {
        observation: message.to_string(),
    }
}

pub fn desktop_snapshot(executor: &PageExecutor) -> ActionOutcome {
    let desktop = control(executor);
    let target = screen_target(executor, SNAPSHOT_PREFIX);
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        match snapshot_report(&desktop, &target).await {
            Ok(report) => {
                emit_log(&app, "◉ desktop_snapshot");
                Observation::new(report, Instant::now()).verified(true)
            }
            Err(error) => {
                emit_log(&app, "◉ desktop_snapshot failed");
                Observation::new(format!("Error: {error}"), Instant::now())
            }
        }
    });
    ActionOutcome::Async
}

pub fn desktop_click_mark(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let Some(target) = mark_target(action) else {
        return rejected(MARK_REQUIRED);
    };
    let double = action["double"].as_bool().unwrap_or(false);
    let desktop = control(executor);
    let summary = format!("desktop_click_mark {} double={double}", target.number);
    run(executor, summary, CLICK_MARK_SETTLE, async move {
        desktop
            .click_mark(target.number, target.snapshot, double)
            .await
            .map(|_| ())
    })
}

pub fn desktop_type_mark(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let Some(target) = mark_target(action) else {
        return rejected(MARK_REQUIRED);
    };
    let text = action["text"].as_str().unwrap_or_default().to_string();
    if text.is_empty() {
        return rejected(TYPE_WITHOUT_TEXT);
    }
    let desktop = control(executor);
    let summary = format!(
        "desktop_type_mark {} {} chars",
        target.number,
        text.chars().count()
    );
    run(executor, summary, TYPE_MARK_SETTLE, async move {
        desktop
            .type_mark(target.number, target.snapshot, &text)
            .await
            .map(|_| ())
    })
}
