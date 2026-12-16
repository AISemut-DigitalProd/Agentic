use std::time::{Duration, Instant};

use agentic_core::agent::{ActionOutcome, NO_ACTIVE_TAB, Observation};
use agentic_core::tools::{describe_action, page_action_risk};
use serde_json::Value;
use tauri::Webview;

use super::completion::send_when_ready;
use super::wait::{action_wait, is_failed_snippet, logs_snippet};
use super::{WAIT_SELECTOR, active_page};
use crate::agent_host::PageExecutor;
use crate::agent_host::panel_ui::emit_log;
use crate::bridge::{EVAL_TIMEOUT, action_js, eval_async};

const SNIPPET_CHARS: usize = 1200;
const EVAL_SLACK: Duration = Duration::from_millis(600);
const JS_ERROR: &str = "js error";
const NO_RESULT: &str = "ok";
const UNKNOWN_TARGET: &str = "?";

pub fn run_js_action(executor: &PageExecutor, name: &str, action: &Value) -> ActionOutcome {
    let Some(webview) = active_page(executor) else {
        return ActionOutcome::Stop {
            reason: NO_ACTIVE_TAB.into(),
        };
    };
    if name == WAIT_SELECTOR {
        let target = action["selector"]
            .as_str()
            .or_else(|| action["text"].as_str())
            .unwrap_or(UNKNOWN_TARGET);
        executor.log(&format!("⏳ menunggu selector/teks: {target}"));
    } else {
        let tool = format!("browser.{name}");
        if !executor.consent(page_action_risk(name, action), &tool, &page_host(&webview)) {
            return ActionOutcome::Stop {
                reason: format!("{tool} not approved"),
            };
        }
        executor.log(&format!("→ {name} {}", describe_action(action)));
    }
    spawn_js(executor, webview, name, action);
    ActionOutcome::Async
}

fn spawn_js(executor: &PageExecutor, webview: Webview, name: &str, action: &Value) {
    let not_before = Instant::now() + action_wait(name, action);
    let limit = (action_wait(name, action) + EVAL_SLACK).max(EVAL_TIMEOUT);
    let js = action_js(action, &executor.pointer_mode);
    let app = executor.app.clone();
    let name = name.to_string();
    send_when_ready(executor.completions.clone(), async move {
        let snippet = snippet_of(eval_async(&webview, &js, limit).await);
        if logs_snippet(&name, &snippet) {
            emit_log(&app, &format!("  ↳ {snippet}"));
        }
        Observation::new(format!("Hasil aksi {name}: {snippet}"), not_before)
            .failed(is_failed_snippet(&snippet))
    });
}

fn snippet_of(result: Result<Value, String>) -> String {
    let text = match result {
        Ok(Value::String(text)) => text,
        Ok(_) => NO_RESULT.to_string(),
        Err(_) => JS_ERROR.to_string(),
    };
    text.chars().take(SNIPPET_CHARS).collect()
}

pub fn page_host(webview: &Webview) -> String {
    webview
        .url()
        .ok()
        .and_then(|url| url.host_str().map(str::to_string))
        .unwrap_or_default()
}
