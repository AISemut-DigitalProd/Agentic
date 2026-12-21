use std::time::{Duration, Instant};

use agentic_core::agent::{ActionOutcome, NO_ACTIVE_TAB, Observation};
use agentic_core::mcp::webmcp::{
    NO_TOOL, SITE_TOOLS_BLOCKED, SiteTool, call_tool_js, invalid_arguments, list_tools_js,
    missing_tool, parse_site_tools, site_result, validate_webmcp_args,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Webview};

use super::active_page;
use super::completion::send_when_ready;
use crate::agent_host::PageExecutor;
use crate::agent_host::panel_ui::emit_log;
use crate::bridge::webmcp_consent::site_tools_allowed;
use crate::bridge::{eval, eval_async};

const SITE_TOOL_TIMEOUT: Duration = Duration::from_secs(30);
const TOOL_CALL_FAILED: &str = "ERR tool call";

pub fn call_site_tool(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let Some(webview) = active_page(executor) else {
        return ActionOutcome::Stop {
            reason: NO_ACTIVE_TAB.into(),
        };
    };
    let tool = action["tool"].as_str().unwrap_or_default().to_string();
    let arguments = action.get("arguments").cloned().unwrap_or(json!({}));
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let text = run_site_tool(&app, &webview, &tool, &arguments).await;
        Observation::new(text, Instant::now())
    });
    ActionOutcome::Async
}

async fn run_site_tool(
    app: &AppHandle,
    webview: &Webview,
    tool: &str,
    arguments: &Value,
) -> String {
    let url = webview.url().map(|url| url.to_string()).unwrap_or_default();
    if !site_tools_allowed(app, &url) {
        return site_result(tool, SITE_TOOLS_BLOCKED);
    }
    let listed = eval(webview, &list_tools_js()).await.unwrap_or(Value::Null);
    let tools = parse_site_tools(&listed);
    let Some(found) = tools.iter().find(|candidate| candidate.name == tool) else {
        return missing_tool(tool, &tools);
    };
    if let Err(error) = check_arguments(found, arguments) {
        emit_log(app, &format!("✕ Argumen tool situs tidak valid: {error}"));
        return invalid_arguments(tool, &error);
    }
    emit_log(app, &format!("🧩 webmcp {tool}"));
    let raw = eval_async(webview, &call_tool_js(tool, arguments), SITE_TOOL_TIMEOUT).await;
    match raw.as_ref().map(Value::as_str) {
        Ok(Some(NO_TOOL)) => missing_tool(tool, &tools),
        Ok(Some(text)) => site_result(tool, text),
        _ => site_result(tool, TOOL_CALL_FAILED),
    }
}

fn check_arguments(tool: &SiteTool, arguments: &Value) -> Result<(), String> {
    if tool.schema.is_null() {
        return Ok(());
    }
    validate_webmcp_args(arguments, &tool.schema)
}
