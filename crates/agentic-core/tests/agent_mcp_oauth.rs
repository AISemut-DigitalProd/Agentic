#[path = "support/fake_mcp.rs"]
mod fake_mcp;
#[path = "support/mcp_harness.rs"]
mod mcp_harness;
#[path = "support/oauth_discovery.rs"]
mod oauth_discovery;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use agentic_core::agent::OAUTH_WAIT_STATUS;
use agentic_core::mcp::InstallRequest;
use mcp_harness::{has_tool_reply, hub_with_fake, settle, start, tool_texts};
use oauth_discovery::mount_discovery;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use tempfile::TempDir;
use wiremock::MockServer;

#[tokio::test(flavor = "multi_thread")]
async fn oauth_required_opens_login_tab_and_pauses() {
    let mock = MockServer::start().await;
    mount_discovery(&mock, true).await;
    let dir = TempDir::new().unwrap();
    let hub = hub_with_fake(dir.path());
    let remote = json!({"name": "canva", "url": format!("{}/mcp", mock.uri())});
    hub.config()
        .install(&InstallRequest::from_action(&remote))
        .unwrap();
    let call = reply_with_call("mcp_tools", json!({"server": "canva"}));
    let mut run = start(hub, vec![call, text_reply("")]);
    settle(&mut run.rt, |rt| rt.state.paused).await;
    let opened = run.executor.0.lock().unwrap().clone();
    assert_eq!(opened[0]["action"], "open_tab");
    let url = opened[0]["url"].as_str().unwrap();
    assert!(
        url.starts_with(&format!("{}/authorize?", mock.uri())),
        "{url}"
    );
    assert_eq!(run.rt.state.status_text, OAUTH_WAIT_STATUS);
    assert!(!run.rt.state.running);
    assert_eq!(
        tool_texts(&run.rt)[0],
        "The OAuth page for MCP server 'canva' is open. After the user signs in and clicks Resume, retry the MCP call for 'canva'."
    );
    assert!(
        run.ui
            .lines()
            .iter()
            .any(|line| line.starts_with("🔐 MCP 'canva'"))
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn oauth_start_failure_is_reported_and_run_continues() {
    let mock = MockServer::start().await;
    mount_discovery(&mock, false).await;
    let dir = TempDir::new().unwrap();
    let hub = hub_with_fake(dir.path());
    let remote = json!({"name": "canva", "url": format!("{}/mcp", mock.uri())});
    hub.config()
        .install(&InstallRequest::from_action(&remote))
        .unwrap();
    let call = reply_with_call("mcp_tools", json!({"server": "canva"}));
    let mut run = start(hub, vec![call, text_reply("")]);
    settle(&mut run.rt, has_tool_reply).await;
    assert_eq!(
        tool_texts(&run.rt)[0],
        "MCP 'canva' requires OAuth but failed to start the OAuth flow: OAuth server does not support Dynamic Client Registration"
    );
    assert!(!run.rt.state.paused);
}
