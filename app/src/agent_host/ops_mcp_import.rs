use agentic_core::external::{discover_mcp_servers, import_mcp_servers};
use agentic_core::mcp::McpConfig;
use agentic_core::project_trust::ProjectTrust;
use agentic_core::settings::home_dir;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use crate::state::AppState;

const DISCOVER_OP: &str = "mcpImportDiscover";
const IMPORT_OP: &str = "mcpImport";
const DISCOVER_EVENT: &str = "mcpImportDiscovered";
const IMPORT_EVENT: &str = "mcpImportResult";

pub fn handle(app: &AppHandle, op: &str, _payload: &Value) -> bool {
    match op {
        DISCOVER_OP => emit(app, DISCOVER_EVENT, discover(app)),
        IMPORT_OP => emit(app, IMPORT_EVENT, import(app)),
        _ => return false,
    }
    true
}

fn discover(app: &AppHandle) -> Value {
    let include_project = project_trusted(app);
    let servers: Vec<Value> = discover_mcp_servers(&home_dir(), include_project)
        .into_iter()
        .map(|found| json!({"source": found.source, "name": found.request.name}))
        .collect();
    json!({"ok": true, "servers": servers})
}

fn import(app: &AppHandle) -> Value {
    let paths = app.state::<AppState>().paths.clone();
    let config = McpConfig::new(paths.mcp_file());
    let report = import_mcp_servers(&home_dir(), &config, project_trusted(app));
    json!({
        "ok": true,
        "imported": report.imported,
        "skipped": report.skipped,
        "failed": report.failed,
    })
}

fn project_trusted(app: &AppHandle) -> bool {
    let paths = &app.state::<AppState>().paths;
    ProjectTrust::for_paths(paths).is_trusted(&home_dir())
}
