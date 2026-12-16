#[path = "support/fake_mcp.rs"]
mod fake_mcp;

use std::sync::{Arc, Mutex};

use agentic_core::llm::{ChatRequest, LlmClient, ModelSpec};
use agentic_core::mcp::oauth::TokenStore;
use agentic_core::mcp::{
    InstallRequest, LlmSampler, McpConfig, McpHub, SampleFuture, SamplingHandler, SamplingPort,
    StdioPool, sampling_messages,
};
use agentic_core::settings::AppPaths;
use fake_mcp::fake_server;
use serde_json::{Value, json};
use tempfile::TempDir;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[derive(Default)]
struct EchoSampler {
    seen: Mutex<Vec<Value>>,
    fail: bool,
}

impl SamplingPort for EchoSampler {
    fn sample(&self, messages: Vec<Value>) -> SampleFuture {
        let last = messages
            .last()
            .map(|m| m["content"].clone())
            .unwrap_or_default();
        self.seen.lock().unwrap().extend(messages);
        let fail = self.fail;
        Box::pin(async move {
            if fail {
                return Err("boom".into());
            }
            Ok(format!("echo:{}", last.as_str().unwrap_or_default()))
        })
    }
}

fn sampling_call() -> Value {
    json!({"name": "ask_client", "arguments": {
        "method": "sampling/createMessage",
        "params": {
            "systemPrompt": "be brief",
            "messages": [{"role": "user", "content": {"type": "text", "text": "hi"}}],
            "maxTokens": 50
        }
    }})
}

async fn sample_through(sampler: Arc<dyn SamplingPort>) -> Value {
    let pool = StdioPool::new(Arc::new(SamplingHandler::new(sampler)));
    let result = pool
        .call(&fake_server("fake"), "tools/call", sampling_call())
        .await
        .unwrap();
    pool.shutdown().await;
    serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap()
}

#[tokio::test]
async fn server_sampling_requests_are_answered() {
    let sampler = Arc::new(EchoSampler::default());
    let reply = sample_through(sampler.clone()).await;
    assert_eq!(reply["result"]["role"], "assistant");
    assert_eq!(reply["result"]["content"]["text"], "echo:hi");
    assert_eq!(reply["result"]["model"], "aisemut-agentic");
    let seen = sampler.seen.lock().unwrap().clone();
    assert_eq!(
        seen,
        vec![
            json!({"role": "system", "content": "be brief"}),
            json!({"role": "user", "content": "hi"})
        ]
    );
}

#[tokio::test]
async fn sampling_failures_return_an_error_text() {
    let sampler = Arc::new(EchoSampler {
        fail: true,
        ..EchoSampler::default()
    });
    let reply = sample_through(sampler).await;
    assert_eq!(reply["result"]["content"]["text"], "sampling error: boom");
}

#[tokio::test]
async fn llm_sampler_routes_through_the_llm_client() {
    let llm = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "choices": [{"message": {"role": "assistant", "content": "sampled!"}}]
        })))
        .mount(&llm)
        .await;
    let model = ModelSpec {
        label: "Qwen".into(),
        base_url: format!("{}/v1", llm.uri()),
        model: "qwen".into(),
        ..Default::default()
    };
    let template = ChatRequest {
        models: vec![model],
        ..Default::default()
    };
    let client = Arc::new(LlmClient::new(reqwest::Client::new()));
    let sampler = Arc::new(LlmSampler::new(client, template));
    let dir = TempDir::new().unwrap();
    let paths = AppPaths::at(dir.path());
    let config = McpConfig::new(paths.mcp_file());
    let fake = fake_server("fake");
    let install = json!({"name": "fake", "command": fake.command, "args": fake.args});
    config
        .install(&InstallRequest::from_action(&install))
        .unwrap();
    let pool = StdioPool::new(Arc::new(SamplingHandler::new(sampler)));
    let hub = McpHub::new(config, TokenStore::new(paths)).with_stdio(pool);
    let arguments = sampling_call()["arguments"].clone();
    let result = hub
        .call_tool("fake", "ask_client", arguments)
        .await
        .unwrap();
    hub.shutdown().await;
    assert!(result.to_string().contains("sampled!"), "{result}");
    let sent: Value =
        serde_json::from_slice(&llm.received_requests().await.unwrap()[0].body).unwrap();
    assert_eq!(sent["messages"][1]["content"], "hi");
    assert!(
        sent.get("tools")
            .is_none_or(|tools| tools.as_array().is_none_or(Vec::is_empty))
    );
}

#[test]
fn array_content_parts_are_joined() {
    let params =
        json!({"messages": [{"role": "assistant", "content": [{"text": "a"}, {"text": "b"}]}]});
    assert_eq!(
        sampling_messages(&params),
        vec![json!({"role": "assistant", "content": "a\nb"})]
    );
}
