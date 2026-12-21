#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use agentic_core::agent::{AgentRuntime, MemoryEmbedder};
use agentic_core::memory::{EmbeddingConfig, MemoryStore, MemoryTarget};
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use stub_ports::{PageStub, QueueLlm, Runtime, tool_contents};
use tempfile::TempDir;
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

const POLL: Duration = Duration::from_millis(10);
const MAX_POLLS: usize = 200;
const DUPLICATE_PREFIX: &str = "Already stored";

async fn similar_provider() -> MockServer {
    let server = MockServer::start().await;
    let body = json!({"data": [{"embedding": [1.0, 0.0]}, {"embedding": [0.99, 0.02]}]});
    Mock::given(path("/v1/embeddings"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(&server)
        .await;
    server
}

async fn run_until_idle(
    store: &MemoryStore,
    server: &MockServer,
    replies: Vec<agentic_core::llm::ChatReply>,
) -> Runtime {
    let (sender, receiver) = channel();
    let llm = QueueLlm::default();
    llm.0.lock().unwrap().extend(replies);
    let embedder = MemoryEmbedder {
        http: reqwest::Client::new(),
        config: EmbeddingConfig {
            base_url: format!("{}/v1", server.uri()),
            model: "embed-small".into(),
            api_key: None,
        },
        handle: tokio::runtime::Handle::current(),
        completions: sender,
    };
    let ui = RecordingUi::default();
    let mut rt = AgentRuntime::new(PageStub, llm, ui.clone(), receiver)
        .with_memory(store.clone())
        .with_memory_embedder(embedder);
    rt.start("SYS", "task", Instant::now());
    for _ in 0..MAX_POLLS {
        rt.tick(Instant::now());
        tokio::time::sleep(POLL).await;
        if last_content(&rt).starts_with(DUPLICATE_PREFIX) {
            break;
        }
    }
    assert!(ui.lines().contains(&"🧠 diingat: Gemar kopi".to_string()));
    rt
}

#[tokio::test(flavor = "multi_thread")]
async fn remember_skips_semantic_duplicates_through_completion() {
    let dir = TempDir::new().unwrap();
    let store = MemoryStore::at(dir.path().to_path_buf());
    store.add(MemoryTarget::Memory, "Suka kopi").unwrap();
    let server = similar_provider().await;
    let remember = reply_with_call("remember", json!({"text": "Gemar kopi"}));
    let add = reply_with_call("memory", json!({"op": "add", "text": "Gemar ngopi"}));
    let mut second = add;
    second.tool_calls[0].id = "call_1".into();
    let rt = run_until_idle(&store, &server, vec![remember, second, text_reply("")]).await;
    assert_eq!(store.list(MemoryTarget::Memory), ["Suka kopi"]);
    let contents = tool_contents(&rt);
    assert_eq!(contents[0], "ok: remember text=Gemar kopi");
    assert_eq!(
        contents[1],
        "Already stored in MEMORY.md (similar): Suka kopi"
    );
}

fn last_content(rt: &Runtime) -> String {
    let last = rt.state.messages.last().unwrap();
    last["content"].as_str().unwrap_or_default().to_string()
}
