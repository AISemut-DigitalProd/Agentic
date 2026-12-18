use std::time::Instant;

use agentic_core::agent::{ActionOutcome, NO_ACTIVE_TAB, Observation};
use agentic_core::safety::{PAGE_LABEL, fence_untrusted_content};
use serde_json::Value;

use super::active_page;
use super::completion::send_when_ready;
use crate::agent_host::PageExecutor;
use crate::agent_host::panel_ui::emit_log;
use crate::bridge::{CONTEXT_JS, eval};

const READ_DIAGNOSTICS_JS: &str = "JSON.stringify({url:location.href,title:document.title,diag:(window.__agenticDiag||{console:[],errors:[],network:[]})})";
const NO_CONTEXT: &str = "{\"error\":\"no context\"}";
const INSPECT_FAILED: &str = "{\"error\":\"inspect failed\"}";
const NO_DIAGNOSTICS: &str = "null";
const DIAGNOSTICS_FAILED: &str = "{\"error\":\"diagnostics unavailable\"}";

pub fn inspect_page(executor: &PageExecutor) -> ActionOutcome {
    let Some(webview) = active_page(executor) else {
        return no_active_tab();
    };
    executor.log("🔎 browser_inspect_page");
    send_when_ready(executor.completions.clone(), async move {
        let text = text_or(eval(&webview, CONTEXT_JS).await, NO_CONTEXT, INSPECT_FAILED);
        Observation::new(fence_untrusted_content(PAGE_LABEL, &text), Instant::now())
    });
    ActionOutcome::Async
}

pub fn browser_diagnostics(executor: &PageExecutor) -> ActionOutcome {
    let Some(webview) = active_page(executor) else {
        return no_active_tab();
    };
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let result = eval(&webview, READ_DIAGNOSTICS_JS).await;
        let text = text_or(result, NO_DIAGNOSTICS, DIAGNOSTICS_FAILED);
        emit_log(&app, "🩺 browser_get_diagnostics");
        Observation::new(text, Instant::now())
    });
    ActionOutcome::Async
}

fn text_or(result: Result<Value, String>, not_text: &str, failed: &str) -> String {
    match result {
        Ok(Value::String(text)) => text,
        Ok(_) => not_text.to_string(),
        Err(_) => failed.to_string(),
    }
}

fn no_active_tab() -> ActionOutcome {
    ActionOutcome::Stop {
        reason: NO_ACTIVE_TAB.into(),
    }
}
