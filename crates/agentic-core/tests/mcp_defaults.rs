use std::fs;

use agentic_core::mcp::{
    DEFAULT_SERVER_NAMES, MCP_MEMORY_FILE, MEMORY_FILE_ENV, McpConfig, ensure_default_servers,
};
use agentic_core::settings::AppPaths;
use tempfile::TempDir;

#[test]
fn first_run_writes_the_default_servers() {
    let dir = TempDir::new().unwrap();
    let paths = AppPaths::at(dir.path());
    assert_eq!(
        ensure_default_servers(&paths),
        Ok(DEFAULT_SERVER_NAMES.len())
    );
    let servers = McpConfig::new(paths.mcp_file()).enabled();
    let mut names: Vec<_> = servers.iter().map(|server| server.name.as_str()).collect();
    let mut expected = DEFAULT_SERVER_NAMES.to_vec();
    names.sort_unstable();
    expected.sort_unstable();
    assert_eq!(names, expected);
    let memory = servers
        .iter()
        .find(|server| server.name == "memory")
        .unwrap();
    let memory_file = paths.data_dir.join(MCP_MEMORY_FILE);
    assert_eq!(memory.env[MEMORY_FILE_ENV], memory_file.to_string_lossy());
    assert!(
        servers
            .iter()
            .all(|server| server.command.as_deref() == Some("npx"))
    );
}

#[test]
fn existing_config_is_never_touched() {
    let dir = TempDir::new().unwrap();
    let paths = AppPaths::at(dir.path());
    fs::create_dir_all(&paths.config_dir).unwrap();
    let user_config = r#"{"servers":{}}"#;
    fs::write(paths.mcp_file(), user_config).unwrap();
    assert_eq!(ensure_default_servers(&paths), Ok(0));
    assert_eq!(fs::read_to_string(paths.mcp_file()).unwrap(), user_config);
}

#[test]
fn removed_defaults_stay_removed() {
    let dir = TempDir::new().unwrap();
    let paths = AppPaths::at(dir.path());
    ensure_default_servers(&paths).unwrap();
    let config = McpConfig::new(paths.mcp_file());
    config.remove("canva").unwrap();
    assert_eq!(ensure_default_servers(&paths), Ok(0));
    assert!(config.servers().iter().all(|server| server.name != "canva"));
}
