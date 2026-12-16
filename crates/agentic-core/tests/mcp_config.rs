use std::fs;
use std::os::unix::fs::PermissionsExt;

use agentic_core::mcp::{
    ENDPOINT_POLICY_ERROR, InstallRequest, McpConfig, parse_servers, sanitize_name, transport_url,
};
use agentic_core::settings::AppPaths;
use serde_json::json;
use tempfile::TempDir;

fn config() -> (TempDir, McpConfig) {
    let dir = TempDir::new().unwrap();
    let path = AppPaths::at(dir.path()).mcp_file();
    (dir, McpConfig::new(path))
}

fn stdio_request(name: &str) -> InstallRequest {
    InstallRequest::from_action(&json!({
        "name": name, "command": "npx", "args": ["-y", "@acme/mcp"]
    }))
}

#[test]
fn mcp_file_lives_in_the_config_dir() {
    let dir = TempDir::new().unwrap();
    let paths = AppPaths::at(dir.path());
    assert_eq!(paths.mcp_file(), paths.config_dir.join("mcp.json"));
}

#[test]
fn install_toggle_and_remove_roundtrip() {
    let (_dir, cfg) = config();
    assert_eq!(
        cfg.install(&stdio_request("Canva MCP")).unwrap(),
        "canva-mcp"
    );
    let server = cfg.find_enabled("canva-mcp").unwrap();
    assert_eq!(server.command.as_deref(), Some("npx"));
    assert_eq!(server.args, ["-y", "@acme/mcp"]);
    cfg.set_enabled("canva-mcp", false).unwrap();
    assert!(cfg.find_enabled("canva-mcp").is_err());
    assert_eq!(cfg.servers().len(), 1);
    cfg.remove("Canva MCP").unwrap();
    assert!(cfg.servers().is_empty());
    assert!(cfg.remove("canva-mcp").is_err());
}

#[test]
fn config_file_is_private() {
    let (_dir, cfg) = config();
    cfg.install(&stdio_request("fs")).unwrap();
    let mode = fs::metadata(cfg.path()).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
}

#[test]
fn install_requires_transport_and_secure_url() {
    let (_dir, cfg) = config();
    let bare = InstallRequest::from_action(&json!({"name": "x"}));
    assert!(cfg.install(&bare).is_err());
    let plain =
        InstallRequest::from_action(&json!({"name": "x", "url": "http://mcp.example.test"}));
    assert_eq!(cfg.install(&plain).unwrap_err(), ENDPOINT_POLICY_ERROR);
    let remote = InstallRequest::from_action(
        &json!({"name": "remote", "url": "https://mcp.example.test/rpc"}),
    );
    cfg.install(&remote).unwrap();
    let listed = cfg.list_json(|name| name == "remote");
    assert_eq!(listed[0]["transport"], "http");
    assert_eq!(listed[0]["hasToken"], true);
    assert_eq!(listed[0]["source"], "aisemut-agentic");
}

#[test]
fn transport_requires_tls_for_non_loopback_endpoints() {
    for valid in [
        "https://mcp.example.test/rpc",
        "http://127.0.0.1:5000/rpc",
        "http://[::1]:5000/rpc",
        "http://localhost:8080/mcp",
    ] {
        assert!(transport_url(valid).is_ok(), "{valid}");
    }
    for invalid in [
        "http://mcp.example.test/rpc",
        "http://localhost.example.test/rpc",
        "https://user@mcp.example.test/rpc",
        "https://mcp.example.test/rpc#fragment",
        "file:///tmp/mcp",
    ] {
        assert!(transport_url(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn names_are_sanitized() {
    assert_eq!(sanitize_name("  My Server! ").unwrap(), "my-server");
    assert!(sanitize_name("!!!").is_err());
}

#[test]
fn parses_known_root_keys_and_skips_entries_without_transport() {
    let value = json!({
        "mcpServers": {"a": {"command": "uvx", "disabled": true}, "b": {"env": {}}},
        "mcp": {"panel": {"url": "https://p.example.test", "headers": {"Authorization": "Bearer t"}}}
    });
    let servers = parse_servers(&value);
    assert_eq!(servers.len(), 2);
    assert!(!servers[0].enabled);
    assert_eq!(servers[1].headers["Authorization"], "Bearer t");
}

#[test]
fn other_agent_configs_are_never_read() {
    let (dir, cfg) = config();
    let foreign = json!({"mcpServers": {"leak": {"command": "npx"}}}).to_string();
    fs::write(dir.path().join(".claude.json"), &foreign).unwrap();
    fs::create_dir_all(dir.path().join(".cursor")).unwrap();
    fs::write(dir.path().join(".cursor/mcp.json"), &foreign).unwrap();
    assert!(cfg.servers().is_empty());
    assert!(cfg.find_enabled("leak").is_err());
}

#[test]
fn malformed_config_reads_as_empty() {
    let (_dir, cfg) = config();
    fs::create_dir_all(cfg.path().parent().unwrap()).unwrap();
    fs::write(cfg.path(), "[1,2]").unwrap();
    assert!(cfg.servers().is_empty());
    cfg.install(&stdio_request("fs")).unwrap();
    assert_eq!(cfg.servers().len(), 1);
}
