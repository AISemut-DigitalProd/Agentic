#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use agentic_core::agent::{AgentRuntime, HarnessSetup};
use agentic_core::files::FileTools;
use agentic_core::guard::{FAILURE_NAG, unrecovered_failures};
use agentic_core::harness::{
    OverlayKind, PreflightReport, Reflection, load_library_at, record_lesson_at,
};
use agentic_core::llm::ChatReply;
use agentic_core::settings::AppPaths;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use stub_ports::{PageStub, QueueLlm, Runtime, tool_contents};
use tempfile::TempDir;

const TICKS: u32 = 30;
const STEP: Duration = Duration::from_secs(2);
const FULL_REPORT_ANSWER: &str = "The HTML report shows sales per month with verified totals. ";
const CLEAN_HTML: &str = "<html><body><h1>Sales report</h1><p>All figures verified against the ledger.</p></body></html>";

fn setup(dir: &TempDir) -> HarnessSetup {
    HarnessSetup {
        library: AppPaths::at(dir.path()).harness_library_file(),
        preflight: PreflightReport {
            models_count: 1,
            orchestration_mode: "single".into(),
            python_sandbox: "offline".into(),
            ..PreflightReport::default()
        },
    }
}

fn run(dir: &TempDir, task: &str, replies: Vec<ChatReply>) -> (Runtime, RecordingUi) {
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    llm.0.lock().unwrap().extend(replies);
    let (_sender, receiver) = channel();
    let tools = FileTools::new(&AppPaths::at(dir.path()), dir.path());
    let mut rt = AgentRuntime::new(PageStub, llm, ui.clone(), receiver)
        .with_files(tools)
        .with_harness(setup(dir));
    let start = Instant::now();
    rt.start("SYS", task, start);
    for tick in 0..TICKS {
        rt.tick(start + STEP * tick);
    }
    (rt, ui)
}

#[test]
fn preflight_and_matching_overlays_enter_the_system_prompt() {
    let dir = TempDir::new().unwrap();
    let lesson = Reflection {
        kind: OverlayKind::ToolGuidance,
        scope: "docker".into(),
        lesson: "Use docker compose for local stacks.".into(),
        keywords: vec!["docker".into()],
    };
    record_lesson_at(&setup(&dir).library, &lesson, true);
    let (rt, _) = run(&dir, "deploy the docker stack", vec![text_reply("ok")]);
    let system = rt.state.messages[0]["content"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        system.contains("[PREFLIGHT] models=1; mode=single, lead=none"),
        "{system}"
    );
    assert!(
        system.contains("[HARNESS OVERLAYS]\n- [tool/docker] Use docker compose for local stacks.")
    );
    let (other, _) = run(&dir, "summarize a paper", vec![text_reply("ok")]);
    assert!(
        !other
            .state
            .extra_system_context
            .contains("[HARNESS OVERLAYS]")
    );
}

#[test]
fn done_reflects_a_failed_then_recovered_run_into_the_library() {
    let dir = TempDir::new().unwrap();
    let replies = vec![
        reply_with_call("render_openui", json!({"title": "Chart"})),
        reply_with_call("render_html", json!({"name": "report", "html": CLEAN_HTML})),
        reply_with_call("done", json!({"summary": "report ready"})),
        reply_with_call(
            "done",
            json!({"summary": "report ready as HTML; the OpenUI chart failed"}),
        ),
        reply_with_call("done", json!({"summary": FULL_REPORT_ANSWER.repeat(8)})),
    ];
    let (rt, ui) = run(&dir, "render sales chart", replies);
    assert_eq!(rt.state.succeeded_tool_names, ["render_html"]);
    assert_eq!(rt.state.failed_tool_traces[0].0, "render_openui");
    let library = load_library_at(&setup(&dir).library);
    let recovery = library
        .lessons
        .iter()
        .find(|entry| entry.scope == "workflow")
        .expect("recovery lesson");
    assert!(
        recovery
            .lesson
            .starts_with("Recovery pattern: render_openui failed, then render_html worked.")
    );
    assert!(
        ui.lines()
            .iter()
            .any(|line| line.starts_with("🧠 Harness² Reflector: "))
    );
}

#[test]
fn render_self_judge_logs_issues_and_asks_for_an_in_place_repair() {
    let dir = TempDir::new().unwrap();
    let broken = reply_with_call(
        "render_html",
        json!({"name": "deck", "html": "<html><body><p>cut"}),
    );
    let (rt, ui) = run(&dir, "make a deck", vec![broken, text_reply("selesai")]);
    let observation = &tool_contents(&rt)[0];
    assert!(
        observation.contains("\n\nSELF-JUDGE: Regenerate a complete html document."),
        "{observation}"
    );
    assert!(
        observation
            .contains("Repair in place with render_html (name: \"deck\", mode: \"replace\").")
    );
    assert!(observation.contains("THE CARD IS BROKEN"), "{observation}");
    assert!(
        ui.lines()
            .iter()
            .any(|line| line.starts_with("⚖️ Self-Judge: artifact is empty or too small"))
    );
    let clean = reply_with_call("render_html", json!({"name": "ok", "html": CLEAN_HTML}));
    let (rt, ui) = run(&dir, "make a page", vec![clean, text_reply("selesai")]);
    assert!(!tool_contents(&rt)[0].contains("SELF-JUDGE"));
    assert!(!ui.lines().iter().any(|line| line.starts_with("⚖️")));
}

#[test]
fn broken_card_cannot_be_reported_as_finished() {
    let dir = TempDir::new().unwrap();
    let clean = reply_with_call("render_html", json!({"name": "chart", "html": CLEAN_HTML}));
    let broken = reply_with_call(
        "render_html",
        json!({"name": "chart", "html": "<html><body><p>cut"}),
    );
    let claim = text_reply("Chart sudah ditampilkan.");
    let (rt, _ui) = run(
        &dir,
        "make a chart",
        vec![clean, broken, claim, text_reply("Chart sudah ditampilkan.")],
    );
    assert_eq!(
        unrecovered_failures(&rt.state),
        vec!["render_html".to_string()]
    );
    let marker = FAILURE_NAG.split('[').next().unwrap_or_default();
    assert!(
        rt.state
            .messages
            .iter()
            .filter_map(|message| message["content"].as_str())
            .any(|text| text.starts_with(marker))
    );
}
