use std::fs;

use agentic_core::mcp::McpConfig;
use agentic_core::project_trust::{ProjectGate, ProjectTrust};
use agentic_core::sandbox::Origin;
use agentic_core::settings::AppPaths;
use tempfile::TempDir;

const GLOBAL_CONFIG: &str = r#"{"servers":{"shared":{"command":"global-shared"}}}"#;
const PROJECT_CONFIG: &str =
    r#"{"mcpServers":{"local":{"command":"project-local"},"shared":{"command":"project-shared"}}}"#;

fn project_with_mcp() -> TempDir {
    let project = TempDir::new().unwrap();
    fs::write(project.path().join(".mcp.json"), PROJECT_CONFIG).unwrap();
    project
}

fn config_for(app: &TempDir, gate: &ProjectGate) -> McpConfig {
    let paths = AppPaths::at(app.path());
    fs::create_dir_all(paths.mcp_file().parent().unwrap()).unwrap();
    fs::write(paths.mcp_file(), GLOBAL_CONFIG).unwrap();
    McpConfig::new(paths.mcp_file()).with_project_file(gate.mcp_file())
}

#[test]
fn untrusted_project_mcp_file_is_not_loaded() {
    let (app, project) = (TempDir::new().unwrap(), project_with_mcp());
    let trust = ProjectTrust::for_paths(&AppPaths::at(app.path()));
    let gate = ProjectGate::resolve(&trust, project.path());
    assert!(gate.mcp_file().is_none());
    let names: Vec<String> = config_for(&app, &gate)
        .servers()
        .into_iter()
        .map(|s| s.name)
        .collect();
    assert_eq!(names, vec!["shared".to_string()]);
}

#[test]
fn trusted_project_servers_load_as_project_origin_without_overriding_global() {
    let (app, project) = (TempDir::new().unwrap(), project_with_mcp());
    let trust = ProjectTrust::for_paths(&AppPaths::at(app.path()));
    trust.trust(project.path()).unwrap();
    let gate = ProjectGate::resolve(&trust, project.path());
    let servers = config_for(&app, &gate).servers();
    let shared = servers.iter().find(|s| s.name == "shared").unwrap();
    assert_eq!(shared.command.as_deref(), Some("global-shared"));
    assert_eq!(shared.origin, Origin::Global);
    let local = servers.iter().find(|s| s.name == "local").unwrap();
    assert_eq!(local.origin, Origin::Project);
}
