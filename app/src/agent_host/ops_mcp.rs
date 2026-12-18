use agentic_core::mcp::oauth::TokenStore;
use agentic_core::mcp::{McpConfig, McpHub, McpStatus, status_summary};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use crate::state::AppState;

const MCP_STATUS_EVENT: &str = "mcpStatus";
const MCP_CHECK_OP: &str = "mcpCheck";
const MCP_REFRESH_OP: &str = "mcpRefresh";
const NAME_KEY: &str = "name";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    if op != MCP_CHECK_OP && op != MCP_REFRESH_OP {
        return false;
    }
    let only = payload[NAME_KEY].as_str().map(str::to_string);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let statuses = check_servers(&app, only.as_deref()).await;
        emit(&app, MCP_STATUS_EVENT, status_payload(&statuses));
    });
    true
}

async fn check_servers(app: &AppHandle, only: Option<&str>) -> Vec<McpStatus> {
    let paths = app.state::<AppState>().paths.clone();
    let hub = McpHub::new(McpConfig::new(paths.mcp_file()), TokenStore::new(paths));
    let statuses = match only {
        Some(name) => vec![hub.check_named(name).await],
        None => hub.check_all().await,
    };
    hub.shutdown().await;
    statuses
}

fn status_payload(statuses: &[McpStatus]) -> Value {
    json!({"servers": statuses, "summary": status_summary(statuses)})
}
