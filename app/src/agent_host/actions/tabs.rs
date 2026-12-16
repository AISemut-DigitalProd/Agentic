use std::time::Duration;

use agentic_core::agent::ActionOutcome;
use agentic_core::approval::Risk;
use agentic_core::tabs::Tab;
use serde_json::Value;
use tauri::{Manager, Url};

use super::ok_summary;
use crate::agent_host::{PageExecutor, is_web_url};
use crate::state::AppState;
use crate::tabs::{close_tab, open_tab, select_tab};

const OPEN_TAB_SETTLE: Duration = Duration::from_millis(1800);
const SWITCH_TAB_SETTLE: Duration = Duration::from_millis(800);
const CLOSE_TAB_SETTLE: Duration = Duration::from_millis(500);
const OPEN_TAB_WITHOUT_URL: &str = "open_tab without url";
const URL_REJECTED: &str = "URL rejected";

pub fn open_new_tab(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let Some(url) = action["url"].as_str() else {
        return logged(executor, OPEN_TAB_WITHOUT_URL);
    };
    if !is_web_url(url) {
        return logged(executor, URL_REJECTED);
    }
    if !executor.consent(Risk::Write, "browser.open_tab", &host_of(url)) {
        return not_approved("browser.open_tab");
    }
    executor.log(&format!("↗ open_tab {url}"));
    if let Err(error) = open_tab(&executor.app, url.trim()) {
        return logged(executor, &format!("open_tab failed: {error}"));
    }
    settle(action, OPEN_TAB_SETTLE)
}

pub fn switch_to_tab(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let index = tab_index(action);
    let Some(tab) = nth_tab(executor, index) else {
        return logged(executor, &format!("switch_tab index {index} tidak valid"));
    };
    if let Err(error) = select_tab(&executor.app, tab.id) {
        return logged(executor, &format!("switch_tab failed: {error}"));
    }
    executor.log(&format!("⇄ switch_tab {index}"));
    settle(action, SWITCH_TAB_SETTLE)
}

pub fn close_nth_tab(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let index = tab_index(action);
    let Some(tab) = nth_tab(executor, index) else {
        return logged(executor, &format!("close_tab index {index} tidak valid"));
    };
    if !executor.consent(Risk::Write, "browser.close_tab", &host_of(&tab.url)) {
        return not_approved("browser.close_tab");
    }
    if let Err(error) = close_tab(&executor.app, tab.id) {
        return logged(executor, &format!("close_tab failed: {error}"));
    }
    executor.log(&format!("✕ close_tab {index}"));
    settle(action, CLOSE_TAB_SETTLE)
}

pub fn list_open_tabs(executor: &PageExecutor) -> ActionOutcome {
    let tabs = executor.app.state::<AppState>().registry().tabs().to_vec();
    let list: Vec<String> = tabs
        .iter()
        .enumerate()
        .map(|(i, tab)| format!("[t{}] {} <{}>", i + 1, tab.title, tab.url))
        .collect();
    executor.log(&format!("📑 {} tab terbuka", list.len()));
    ActionOutcome::Continue {
        observation: format!("Open tabs:\n{}", list.join("\n")),
    }
}

pub fn host_of(url: &str) -> String {
    Url::parse(url.trim())
        .ok()
        .and_then(|url| url.host_str().map(str::to_string))
        .unwrap_or_default()
}

pub fn not_approved(tool: &str) -> ActionOutcome {
    ActionOutcome::Stop {
        reason: format!("{tool} not approved"),
    }
}

fn tab_index(action: &Value) -> usize {
    action["index"].as_u64().unwrap_or_default() as usize
}

fn nth_tab(executor: &PageExecutor, index: usize) -> Option<Tab> {
    let state = executor.app.state::<AppState>();
    let tabs = state.registry().tabs().to_vec();
    index.checked_sub(1).and_then(|i| tabs.get(i).cloned())
}

fn settle(action: &Value, delay: Duration) -> ActionOutcome {
    ActionOutcome::Wait {
        observation: ok_summary(action),
        delay,
    }
}

fn logged(executor: &PageExecutor, message: &str) -> ActionOutcome {
    executor.log(message);
    ActionOutcome::Continue {
        observation: message.to_string(),
    }
}
