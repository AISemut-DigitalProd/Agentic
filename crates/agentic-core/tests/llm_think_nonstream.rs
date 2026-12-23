mod llm_server;

#[path = "support/fake_cli.rs"]
mod fake_cli;

use agentic_core::cli_agents::{CliAgentConfig, cli_base_url, set_cli_configs};
use agentic_core::llm::{ChatReply, LlmClient, ModelSpec, scrub_reply};
use llm_server::{any_chat, model_on, request_for, text_completion};
use wiremock::MockServer;

const CLI_AGENT_ID: &str = "claude";

fn client() -> LlmClient {
    LlmClient::new(reqwest::Client::new())
}

#[tokio::test]
async fn non_streaming_completion_drops_think_blocks() {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(text_completion("<think>secret plan</think>Hello there"))
        .mount(&server)
        .await;
    let request = request_for(vec![model_on("A", &server)], false);
    let reply = client().chat(request).await.unwrap();
    assert_eq!(reply.content, "Hello there");
}

#[tokio::test]
async fn think_only_completion_counts_as_empty_and_fails() {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(text_completion("<think>only thoughts</think>"))
        .mount(&server)
        .await;
    let request = request_for(vec![model_on("A", &server)], false);
    assert!(client().chat(request).await.is_err());
}

#[tokio::test]
async fn cli_model_reply_drops_think_blocks() {
    let dir = tempfile::tempdir().unwrap();
    let binary = fake_cli::script(
        dir.path(),
        "fake-claude",
        "echo '<think>hidden</think>Visible answer'",
    );
    set_cli_configs(vec![CliAgentConfig {
        id: CLI_AGENT_ID.into(),
        enabled: true,
        command: binary.to_string_lossy().into_owned(),
        extra_args: String::new(),
    }]);
    let spec = ModelSpec {
        label: "CLI".into(),
        base_url: cli_base_url(CLI_AGENT_ID),
        model: CLI_AGENT_ID.into(),
        ..ModelSpec::default()
    };
    let reply = client().chat(request_for(vec![spec], false)).await.unwrap();
    assert_eq!(reply.content, "Visible answer");
}

#[test]
fn scrub_reply_keeps_plain_text_and_unclosed_tags() {
    let mut plain = ChatReply {
        content: "a < b and <thinking about it".into(),
        ..ChatReply::default()
    };
    scrub_reply(&mut plain);
    assert_eq!(plain.content, "a < b and <thinking about it");
}
