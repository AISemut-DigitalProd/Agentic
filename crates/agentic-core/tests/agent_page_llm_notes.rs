#[path = "support/fake_browser.rs"]
mod fake_browser;
mod llm_server;
#[path = "support/null_ui.rs"]
mod null_ui;

use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use agentic_core::agent::{ActionExecutor, ActionOutcome, AgentRuntime, LlmBridge, PageAwareLlm};
use agentic_core::context_files::{SITE_NOTE_HEADER, SiteNotes};
use agentic_core::llm::LlmClient;
use fake_browser::FakeBrowser;
use llm_server::{any_chat, model_on, request_for, text_completion};
use null_ui::NullUi;
use serde_json::{Value, json};
use wiremock::MockServer;

const CONTEXT_JS: &str = "snapshot()";
const POLL_INTERVAL: Duration = Duration::from_millis(20);
const POLL_ATTEMPTS: usize = 250;
const NOTE_TEXT: &str = "Send button is bottom right";

struct DoneExecutor;

impl ActionExecutor for DoneExecutor {
    fn execute(&mut self, _action: &Value) -> ActionOutcome {
        ActionOutcome::Done {
            summary: String::new(),
        }
    }
}

async fn request_messages(server: &MockServer) -> Vec<Value> {
    for _ in 0..POLL_ATTEMPTS {
        let requests = server.received_requests().await.unwrap_or_default();
        if let Some(request) = requests.first() {
            let body: Value = serde_json::from_slice(&request.body).unwrap();
            return body["messages"].as_array().cloned().unwrap();
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    }
    panic!("llm never received a request");
}

async fn messages_sent_for_page(url: &str, notes: SiteNotes) -> Vec<String> {
    let server = MockServer::start().await;
    any_chat()
        .respond_with(text_completion("{\"action\":\"done\"}"))
        .mount(&server)
        .await;
    let client = Arc::new(LlmClient::new(reqwest::Client::new()));
    let template = request_for(vec![model_on("A", &server)], false);
    let bridge = LlmBridge::new(client, tokio::runtime::Handle::current(), template);
    let snapshot = json!({"url": url}).to_string();
    let browser = FakeBrowser {
        active: true,
        result: Ok(Value::String(snapshot)),
    };
    let llm = PageAwareLlm::new(bridge, Arc::new(browser), CONTEXT_JS).with_site_notes(notes);
    let (_sender, receiver) = channel();
    let mut runtime = AgentRuntime::new(DoneExecutor, llm, NullUi, receiver);
    runtime.chat("SYS", "task", Instant::now());
    runtime.tick(Instant::now());
    request_messages(&server)
        .await
        .iter()
        .filter_map(|message| message["content"].as_str().map(str::to_string))
        .collect()
}

fn notes_with_example_note() -> (tempfile::TempDir, SiteNotes) {
    let dir = tempfile::tempdir().unwrap();
    let notes = SiteNotes::new(dir.path().to_path_buf());
    notes.save("example.com", NOTE_TEXT).unwrap();
    (dir, notes)
}

#[tokio::test(flavor = "multi_thread")]
async fn site_note_for_the_current_page_reaches_the_model() {
    let (_dir, notes) = notes_with_example_note();
    let sent = messages_sent_for_page("https://app.example.com/inbox", notes).await;
    assert!(
        sent.iter()
            .any(|text| text.starts_with(SITE_NOTE_HEADER) && text.contains(NOTE_TEXT))
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn pages_without_a_note_get_no_note_message() {
    let (_dir, notes) = notes_with_example_note();
    let sent = messages_sent_for_page("https://other.dev/", notes).await;
    assert!(!sent.iter().any(|text| text.starts_with(SITE_NOTE_HEADER)));
}
