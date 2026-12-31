use std::fs;

use agentic_core::external::discover_mcp_servers;
use tempfile::TempDir;

fn home_with_codex(text: &str) -> TempDir {
    let home = TempDir::new().unwrap();
    let dir = home.path().join(".codex");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("config.toml"), text).unwrap();
    home
}

#[test]
fn handles_multiline_arrays_inline_env_and_quoted_names() {
    let home = home_with_codex(
        "[mcp_servers.\"my.server\"]\ncommand = 'run'\nargs = [\n  \"a, b\",\n  \"c\",\n]\nenv = { TOKEN = \"x\" }\n\n[mcp_servers.empty]\nstartup_timeout_sec = 5\n",
    );
    let found = discover_mcp_servers(home.path(), true);
    assert_eq!(found.len(), 1);
    let server = &found[0].request;
    assert_eq!(server.name, "my.server");
    assert_eq!(server.command.as_deref(), Some("run"));
    assert_eq!(server.args, ["a, b", "c"]);
    assert_eq!(server.env["TOKEN"], "x");
}

#[test]
fn invalid_toml_yields_no_servers() {
    let home = home_with_codex("[mcp_servers.x\ncommand = ");
    assert!(discover_mcp_servers(home.path(), true).is_empty());
}
