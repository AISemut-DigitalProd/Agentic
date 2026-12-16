use std::time::Instant;

use agentic_core::agent::{ActionOutcome, NO_ACTIVE_TAB, Observation};
use serde_json::{Value, json};

use super::active_page;
use super::completion::send_when_ready;
use crate::agent_host::PageExecutor;
use crate::agent_host::panel_ui::emit_log;
use crate::bridge::eval;

const TRUE_TEXT: &str = "true";

pub fn assert_js(text: &str) -> String {
    format!(
        "(function(){{var t=document.body?document.body.innerText:'';return t.indexOf({})>=0?'true':'false';}})()",
        json!(text)
    )
}

pub fn assert_text(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let wanted = action["text"].as_str().unwrap_or_default().to_string();
    let Some(webview) = active_page(executor) else {
        return ActionOutcome::Stop {
            reason: NO_ACTIVE_TAB.into(),
        };
    };
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let ok = eval(&webview, &assert_js(&wanted)).await == Ok(json!(TRUE_TEXT));
        let mark = if ok { "✔" } else { "✕" };
        emit_log(&app, &format!("{mark} assert “{wanted}”"));
        Observation::new(format!("assert(“{wanted}”) = {ok}"), Instant::now()).verified(ok)
    });
    ActionOutcome::Async
}
