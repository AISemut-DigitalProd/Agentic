mod completion;
mod inspect;
mod navigation;
mod page;
mod page_guard_actions;
mod tabs;
mod upload_prompt;
mod visual;
mod wait;

use std::time::Duration;

use agentic_core::agent::ActionOutcome;
use agentic_core::tools::{ACTION_KEY, describe_action};
use serde_json::Value;
use tauri::Webview;

pub use navigation::NAVIGATE_SETTLE;
pub use wait::{action_wait, is_failed_snippet};

use super::PageExecutor;
use crate::bridge::JS_ACTIONS;
use crate::tabs::active_webview;

pub(super) const WAIT_SELECTOR: &str = "wait_selector";
const UNKNOWN_WAIT: Duration = Duration::from_millis(600);
const DEFAULT_SUMMARY: &str = "selesai";

pub fn route(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let name = action[ACTION_KEY].as_str().unwrap_or_default();
    if JS_ACTIONS.contains(&name) || name == WAIT_SELECTOR {
        return page::run_js_action(executor, name, action);
    }
    match name {
        "navigate" => navigation::navigate(executor, action["url"].as_str()),
        "back" => navigation::back(executor, action),
        "wait_for" => navigation::wait_for(executor, action),
        "open_tab" => tabs::open_new_tab(executor, action),
        "switch_tab" => tabs::switch_to_tab(executor, action),
        "close_tab" => tabs::close_nth_tab(executor, action),
        "list_tabs" => tabs::list_open_tabs(executor),
        "screenshot" => visual::screenshot(executor),
        "inspect_visual" => visual::inspect_visual(executor, action),
        "inspect_page" => inspect::inspect_page(executor),
        "upload_file" => page_guard_actions::upload_file(executor, action),
        "handle_dialog" => page_guard_actions::handle_dialog(executor, action),
        "browser_diagnostics" => inspect::browser_diagnostics(executor),
        "done" => ActionOutcome::Done {
            summary: action["summary"]
                .as_str()
                .unwrap_or(DEFAULT_SUMMARY)
                .to_string(),
        },
        other => unknown(executor, other),
    }
}

fn unknown(executor: &PageExecutor, name: &str) -> ActionOutcome {
    let message = format!("Unknown action: {name}");
    executor.log(&message);
    ActionOutcome::Wait {
        observation: message,
        delay: UNKNOWN_WAIT,
    }
}

fn ok_summary(action: &Value) -> String {
    let name = action[ACTION_KEY].as_str().unwrap_or_default();
    format!("ok: {name} {}", describe_action(action))
}

fn active_page(executor: &PageExecutor) -> Option<Webview> {
    active_webview(&executor.app)
}
