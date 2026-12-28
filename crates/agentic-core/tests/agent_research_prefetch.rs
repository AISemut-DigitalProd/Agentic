#[path = "support/fake_clock.rs"]
mod fake_clock;
#[path = "support/parental_fixture.rs"]
mod parental_fixture;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use agentic_core::agent::{ActionExecutor, ActionOutcome, AgentRuntime};
use agentic_core::llm::{ChatReply, ToolCall};
use parental_fixture::child_service;
use recording_ui::RecordingUi;
use replies::{MODEL_LABEL, text_reply};
use serde_json::{Value, json};
use stub_ports::QueueLlm;

const TICKS: usize = 12;
const FINAL_TEXT: &str = "selesai";

type Batches = Arc<Mutex<Vec<Vec<Value>>>>;

struct PrefetchProbe(Batches);

impl ActionExecutor for PrefetchProbe {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        ActionOutcome::Continue {
            observation: format!("{} ok", action["action"]),
        }
    }

    fn prefetch(&self, actions: &[Value]) {
        self.0.lock().unwrap().push(actions.to_vec());
    }
}

fn search(query: &str) -> (&'static str, Value) {
    ("web_search", json!({ "query": query }))
}

fn extract(url: &str) -> (&'static str, Value) {
    ("web_extract", json!({ "url": url }))
}

fn batch_reply(calls: &[(&str, Value)]) -> ChatReply {
    ChatReply {
        tool_calls: calls
            .iter()
            .enumerate()
            .map(|(index, (name, arguments))| ToolCall {
                id: format!("call_{index}"),
                name: (*name).to_string(),
                arguments: arguments.clone(),
            })
            .collect(),
        model: MODEL_LABEL.into(),
        used_native_tools: true,
        ..Default::default()
    }
}

fn runtime(
    calls: &[(&str, Value)],
) -> (AgentRuntime<PrefetchProbe, QueueLlm, RecordingUi>, Batches) {
    let batches = Batches::default();
    let llm = QueueLlm::default();
    llm.0
        .lock()
        .unwrap()
        .extend([batch_reply(calls), text_reply(FINAL_TEXT)]);
    let (_sender, receiver) = channel();
    let executor = PrefetchProbe(Arc::clone(&batches));
    let rt = AgentRuntime::new(executor, llm, RecordingUi::default(), receiver);
    (rt, batches)
}

fn run(mut rt: AgentRuntime<PrefetchProbe, QueueLlm, RecordingUi>) {
    let now = Instant::now();
    rt.start("SYS", "task", now);
    for _ in 0..TICKS {
        rt.tick(now);
    }
}

#[test]
fn consecutive_research_calls_are_prefetched_together() {
    let calls = [
        search("kurs usd idr"),
        extract("https://example.com/a"),
        extract("https://example.org/b"),
        ("read_file", json!({ "path": "x.txt" })),
    ];
    let (rt, batches) = runtime(&calls);
    run(rt);
    let batches = batches.lock().unwrap();
    assert_eq!(batches.len(), 1);
    let names: Vec<&str> = batches[0]
        .iter()
        .map(|action| action["action"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["web_search", "web_extract", "web_extract"]);
}

#[test]
fn a_single_research_call_is_not_prefetched() {
    let (rt, batches) = runtime(&[extract("https://example.com/a")]);
    run(rt);
    assert!(batches.lock().unwrap().is_empty());
}

#[test]
fn parental_mode_turns_prefetch_off() {
    let fixture = child_service();
    let calls = [
        extract("https://example.com/a"),
        extract("https://example.org/b"),
    ];
    let (rt, batches) = runtime(&calls);
    run(rt.with_parental(Arc::new(fixture.service)));
    assert!(batches.lock().unwrap().is_empty());
}
