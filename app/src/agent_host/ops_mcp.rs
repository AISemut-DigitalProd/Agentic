use agentic_core::mcp::oauth::TokenStore;
use agentic_core::mcp::{McpConfig, McpHub, McpStatus, status_summary};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use crate::state::AppState;

const MCP_STATUS_EVENT: &str = "mcpStatus";
const MCP_PENDING_EVENT: &str = "mcpPending";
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
        let paths = app.state::<AppState>().paths.clone();
        let hub = McpHub::new(McpConfig::new(paths.mcp_file()), TokenStore::new(paths));
        match only {
            Some(name) => emit_statuses(&app, &[hub.check_named(&name).await]),
            None => check_each_server(&app, &hub).await,
        }
        hub.shutdown().await;
    });
    true
}

async fn check_each_server(app: &AppHandle, hub: &McpHub) {
    let servers = hub.config().enabled();
    let names: Vec<&str> = servers.iter().map(|server| server.name.as_str()).collect();
    emit(app, MCP_PENDING_EVENT, json!({ "names": names }));
    hub.check_each(&servers, |status| emit_statuses(app, &[status]))
        .await;
}

fn emit_statuses(app: &AppHandle, statuses: &[McpStatus]) {
    emit(
        app,
        MCP_STATUS_EVENT,
        json!({"servers": statuses, "summary": status_summary(statuses)}),
    );
}
