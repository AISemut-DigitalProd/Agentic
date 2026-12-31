#![allow(dead_code)]

use std::collections::BTreeMap;

use agentic_core::mcp::McpServer;

pub const FAKE_SERVER_SCRIPT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/fake_mcp_server.py"
);

pub fn fake_server(name: &str) -> McpServer {
    McpServer {
        name: name.to_string(),
        command: Some("python3".into()),
        args: vec![FAKE_SERVER_SCRIPT.into()],
        url: None,
        env: BTreeMap::new(),
        headers: BTreeMap::new(),
        enabled: true,
        origin: agentic_core::sandbox::Origin::Global,
        sandbox: Default::default(),
    }
}
