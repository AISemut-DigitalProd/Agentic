#[path = "support/fake_mcp.rs"]
mod fake_mcp;

use agentic_core::mcp::oauth::TokenStore;
use agentic_core::mcp::{InstallRequest, McpConfig, McpHub, status_summary};
use agentic_core::settings::AppPaths;
use fake_mcp::fake_server;
use serde_json::json;
use tempfile::TempDir;

fn hub_with(dir: &TempDir, servers: &[(&str, &str)]) -> McpHub {
    let paths = AppPaths::at(dir.path());
    let config = McpConfig::new(paths.mcp_file());
    for (name, command) in servers {
        let fake = fake_server(name);
        let request = InstallRequest::from_action(&json!({
            "name": name, "command": command, "args": fake.args
        }));
        config.install(&request).unwrap();
    }
    McpHub::new(config, TokenStore::new(paths))
}

#[tokio::test(flavor = "multi_thread")]
async fn check_lists_tools_resources_and_prompts() {
    let dir = TempDir::new().unwrap();
    let hub = hub_with(&dir, &[("fake", "python3")]);
    let statuses = hub.check_all().await;
    hub.shutdown().await;
    assert_eq!(statuses.len(), 1);
    let status = &statuses[0];
    assert!(status.ok, "{}", status.detail);
    assert_eq!(status.tools.len(), 4);
    assert_eq!(status.resources, vec!["mem://readme"]);
    assert_eq!(status.prompts.len(), 1);
    assert_eq!(status.detail, "4 tool · 1 resource · 1 prompt");
    assert!(status_summary(&statuses).starts_with("fake [ok]"));
}

#[tokio::test(flavor = "multi_thread")]
async fn broken_server_reports_an_error_status() {
    let dir = TempDir::new().unwrap();
    let hub = hub_with(&dir, &[("broken", "agentic-missing-binary")]);
    let status = hub.check_named("broken").await;
    hub.shutdown().await;
    assert!(!status.ok);
    assert!(!status.detail.is_empty());
    assert!(status.tools.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn unknown_server_is_reported_not_found() {
    let dir = TempDir::new().unwrap();
    let hub = hub_with(&dir, &[]);
    let status = hub.check_named("ghost").await;
    assert!(!status.ok);
    assert_eq!(status_summary(&[]), "No MCP servers enabled");
}

#[tokio::test(flavor = "multi_thread")]
async fn check_each_reports_every_server_as_it_answers() {
    let dir = TempDir::new().unwrap();
    let hub = hub_with(
        &dir,
        &[("fake", "python3"), ("broken", "agentic-missing-binary")],
    );
    let servers = hub.config().enabled();
    let mut names = Vec::new();
    hub.check_each(&servers, |status| names.push((status.name, status.ok)))
        .await;
    hub.shutdown().await;
    names.sort();
    assert_eq!(
        names,
        vec![("broken".to_string(), false), ("fake".to_string(), true)]
    );
}
