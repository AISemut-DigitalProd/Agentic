use std::fs;
use std::path::Path;

use agentic_core::external::{discover_mcp_servers, import_mcp_servers};
use agentic_core::mcp::McpConfig;
use tempfile::TempDir;

const SECRET_VALUE: &str = "super-secret-token";

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn populate(home: &Path) {
    write(
        &home.join(".claude.json"),
        r#"{"mcpServers":{"files":{"command":"npx","args":["-y","files-server"],"env":{"TOKEN":"super-secret-token"}}}}"#,
    );
    write(
        &home.join(".mcp.json"),
        r#"{"mcpServers":{"remote":{"url":"https://example.com/mcp"}}}"#,
    );
    write(
        &home.join(".cursor/mcp.json"),
        r#"{"mcpServers":{"cursor-only":{"command":"node","args":["srv.js"]}}}"#,
    );
    write(
        &home.join(".codex/config.toml"),
        "model = \"x\"\n\n[mcp_servers.docs]\ncommand = \"npx\"\nargs = [\"-y\", \"docs-server\"]\n\n[mcp_servers.docs.env]\nAPI_KEY = \"super-secret-token\"\n\n[mcp_servers.web]\nurl = \"https://web.example.com/mcp\"\n",
    );
}

#[test]
fn discovers_servers_from_all_four_locations() {
    let home = TempDir::new().unwrap();
    populate(home.path());
    let mut names: Vec<String> = discover_mcp_servers(home.path(), true)
        .into_iter()
        .map(|found| found.request.name)
        .collect();
    names.sort();
    assert_eq!(names, ["cursor-only", "docs", "files", "remote", "web"]);
}

#[test]
fn codex_toml_keeps_args_and_env() {
    let home = TempDir::new().unwrap();
    populate(home.path());
    let docs = discover_mcp_servers(home.path(), true)
        .into_iter()
        .find(|found| found.request.name == "docs")
        .unwrap();
    assert_eq!(docs.request.command.as_deref(), Some("npx"));
    assert_eq!(docs.request.args, ["-y", "docs-server"]);
    assert_eq!(docs.request.env["API_KEY"], SECRET_VALUE);
}

#[test]
fn import_writes_config_and_report_has_names_only() {
    let home = TempDir::new().unwrap();
    populate(home.path());
    let data = TempDir::new().unwrap();
    let config = McpConfig::new(data.path().join("mcp.json"));
    let report = import_mcp_servers(home.path(), &config, true);
    assert_eq!(report.imported.len(), 5);
    assert!(report.skipped.is_empty());
    assert!(report.failed.is_empty());
    assert!(!format!("{report:?}").contains(SECRET_VALUE));
    let files = config
        .servers()
        .into_iter()
        .find(|server| server.name == "files")
        .unwrap();
    assert_eq!(files.env["TOKEN"], SECRET_VALUE);
}

#[test]
fn existing_servers_are_skipped() {
    let home = TempDir::new().unwrap();
    populate(home.path());
    let data = TempDir::new().unwrap();
    let config = McpConfig::new(data.path().join("mcp.json"));
    import_mcp_servers(home.path(), &config, true);
    let second = import_mcp_servers(home.path(), &config, true);
    assert!(second.imported.is_empty());
    assert_eq!(second.skipped.len(), 5);
}

#[test]
fn missing_files_and_bad_json_yield_nothing() {
    let home = TempDir::new().unwrap();
    assert!(discover_mcp_servers(home.path(), true).is_empty());
    write(&home.path().join(".claude.json"), "not json");
    assert!(discover_mcp_servers(home.path(), true).is_empty());
}

#[test]
fn untrusted_project_file_is_skipped() {
    let home = TempDir::new().unwrap();
    populate(home.path());
    let names: Vec<String> = discover_mcp_servers(home.path(), false)
        .into_iter()
        .map(|found| found.request.name)
        .collect();
    assert!(!names.contains(&"remote".to_string()));
    assert!(names.contains(&"files".to_string()));
}
