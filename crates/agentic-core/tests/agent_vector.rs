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
use serde_json::json;
use stub_ports::{PageStub, QueueLlm, Runtime, tool_contents};
use tempfile::TempDir;

const STEP: Duration = Duration::from_secs(2);
const TICKS: u32 = 12;
const SVG: &str =
    "<!-- editor --><svg width=\"4\">\n  <metadata>m</metadata>\n  <rect width=\"4\"/>\n</svg>";

fn run(dir: &TempDir, replies: Vec<ChatReply>) -> (Runtime, RecordingUi) {
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    llm.0.lock().unwrap().extend(replies);
    let (_sender, receiver) = channel();
    let tools = FileTools::new(&AppPaths::at(dir.path()), dir.path());
    let mut rt = AgentRuntime::new(PageStub, llm, ui.clone(), receiver).with_files(tools);
    let start = Instant::now();
    rt.start("SYS", "optimasi svg", start);
    for tick in 0..TICKS {
        rt.tick(start + STEP * tick);
    }
    (rt, ui)
}

#[test]
fn vector_tools_optimizes_with_the_builtin_and_saves_to_the_workspace() {
    let dir = TempDir::new().unwrap();
    let replies = vec![
        reply_with_call("vector_tools", json!({"svg": SVG, "name": "logo"})),
        reply_with_call(
            "vector_tools",
            json!({"op": "optimize_svg", "svg": "<p>no</p>"}),
        ),
        reply_with_call("vector_tools", json!({})),
        text_reply("selesai"),
    ];
    let (rt, ui) = run(&dir, replies);
    let contents = tool_contents(&rt);
    let saved = AppPaths::at(dir.path()).workspace_dir().join("logo.svg");
    assert!(
        contents[0].starts_with(&format!("vector_tools optimize_svg: {} -> ", SVG.len())),
        "{}",
        contents[0]
    );
    let canonical = fs::canonicalize(&saved).unwrap();
    assert!(contents[0].contains(&format!("Saved {}", canonical.display())), "{}", contents[0]);
    assert_eq!(
        fs::read_to_string(&saved).unwrap(),
        "<svg width=\"4\"><rect width=\"4\"/></svg>"
    );
    assert!(
        contents[1].starts_with("vector_tools optimize_svg error: input is not an SVG document")
    );
    assert!(contents[2].starts_with("[vector-tools] builtin=ready"));
    let logs = ui.lines();
    assert!(logs.contains(&"🧩 vector_tools(optimize_svg)".to_string()));
    assert!(logs.contains(&"🧩 vector_tools(doctor)".to_string()));
}
