#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::fs;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use agentic_core::agent::AgentRuntime;
use agentic_core::files::FileTools;
use agentic_core::llm::ChatReply;
use agentic_core::settings::AppPaths;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::{Value, json};
use stub_ports::{PageStub, QueueLlm, Runtime, tool_contents};
use tempfile::TempDir;

const TICKS: u32 = 30;
const STEP: Duration = Duration::from_secs(2);

fn run(dir: &TempDir, replies: Vec<ChatReply>) -> (Runtime, RecordingUi) {
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    llm.0.lock().unwrap().extend(replies);
    llm.0.lock().unwrap().push_back(text_reply("selesai"));
    let (_sender, receiver) = channel();
    let tools = FileTools::new(&AppPaths::at(dir.path()), dir.path());
    let mut rt = AgentRuntime::new(PageStub, llm, ui.clone(), receiver).with_files(tools);
    let start = Instant::now();
    rt.start("SYS", "task", start);
    for tick in 0..TICKS {
        rt.tick(start + STEP * tick);
    }
    (rt, ui)
}

fn render(name: &str, html: &str, mode: &str) -> ChatReply {
    reply_with_call(
        "render_html",
        json!({"name": name, "html": html, "mode": mode}),
    )
}

#[test]
fn render_html_writes_the_artifact_and_revises_the_same_card() {
    let dir = TempDir::new().unwrap();
    let first = render(
        "Sales Deck",
        "<html><head><title>Sales deck overview</title></head><body><h1>One</h1></body></html>",
        "replace",
    );
    let second = render(
        "sales deck",
        "<html><body><h2>Two</h2></body></html>",
        "append",
    );
    let (rt, ui) = run(&dir, vec![first, second]);
    let contents = tool_contents(&rt);
    assert!(
        contents[0].starts_with("render_html OK: card 'Sales Deck' is revision v1"),
        "{}",
        contents[0]
    );
    assert!(contents[1].contains("is revision v2"), "{}", contents[1]);
    let outputs = rt.outputs();
    assert_eq!(outputs.len(), 1);
    assert_eq!(outputs[0].id, "out-sales-deck");
    assert_eq!(
        outputs[0].url,
        "agentic-artifact://localhost/sales-deck.html"
    );
    let saved = fs::read_to_string(&outputs[0].path).unwrap();
    assert!(
        saved.contains("<h1>One</h1>\n<h2>Two</h2>\n</body>"),
        "{saved}"
    );
    assert!(rt.state.verified);
    assert!(
        ui.lines()
            .iter()
            .any(|line| line.starts_with("▣ render_html "))
    );
}

#[test]
fn render_openui_renders_a_spec_into_its_own_card_and_reports_bad_specs() {
    let dir = TempDir::new().unwrap();
    let spec = json!({"title": "Q4 Report", "components": [{"type": "hero", "title": "Hi"}]});
    let good = reply_with_call("render_openui", spec);
    let bad = reply_with_call(
        "render_openui",
        json!({"title": "Broken", "components": []}),
    );
    let (rt, _) = run(&dir, vec![good, bad]);
    let contents = tool_contents(&rt);
    assert!(
        contents[0].starts_with("render_openui OK: 'Q4 Report'"),
        "{}",
        contents[0]
    );
    assert!(contents[1].starts_with("render_openui failed: OpenUI `components` is empty."));
    let output = &rt.outputs()[0];
    assert_eq!(
        (output.kind.as_str(), output.slug.as_str()),
        ("openui", "openui-q4-report")
    );
    assert!(
        fs::read_to_string(&output.path)
            .unwrap()
            .contains("<h2>Hi</h2>")
    );
}

#[test]
fn deleting_an_output_removes_its_card_and_hydrate_entry() {
    let dir = TempDir::new().unwrap();
    let (mut rt, _) = run(&dir, vec![render("Chart", "<p>x</p>", "replace")]);
    assert_eq!(rt.hydrate_payload()["outputs"][0]["id"], "out-chart");
    rt.delete_output("out-chart");
    assert!(rt.outputs().is_empty());
    assert_eq!(rt.hydrate_payload()["outputs"], Value::Array(Vec::new()));
}
