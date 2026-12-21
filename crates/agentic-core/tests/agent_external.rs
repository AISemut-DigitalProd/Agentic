#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::sync::mpsc::channel;
use std::thread::sleep;
use std::time::{Duration, Instant};

use agentic_core::agent::{AgentRuntime, CompletionEvent, OPENCLI_NEEDS_ARGS};
use agentic_core::approval::Approvals;
use agentic_core::external::ExternalRunner;
use agentic_core::files::FileTools;
use agentic_core::llm::ChatReply;
use agentic_core::settings::AppPaths;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use stub_ports::{PageStub, QueueLlm, Runtime, tool_contents};
use tempfile::TempDir;

const STEP: Duration = Duration::from_millis(500);
const POLL: Duration = Duration::from_millis(10);
const TICKS: u32 = 300;
const EXECUTABLE: u32 = 0o755;
const HANG_TIMEOUT_SECS: u64 = 3;
const EVENT_WAIT: Duration = Duration::from_secs(10);
const HANG_SCRIPT: &str = "#!/bin/sh\nexec sleep 30\n";

fn run(dir: &TempDir, replies: Vec<ChatReply>, expected: usize) -> (Runtime, RecordingUi) {
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    llm.0.lock().unwrap().extend(replies);
    let (sender, receiver) = channel();
    let runner = ExternalRunner {
        completions: sender,
        opencli_dirs: Vec::new(),
        paperbanana_roots: Vec::new(),
    };
    let mut rt = AgentRuntime::new(PageStub, llm, ui.clone(), receiver)
        .with_approvals(Approvals {
            auto_allow: true,
            ..Approvals::default()
        })
        .with_files(FileTools::new(&AppPaths::at(dir.path()), dir.path()))
        .with_external(runner);
    let start = Instant::now();
    rt.start("SYS", "integrasi", start);
    for tick in 0..TICKS {
        rt.tick(start + STEP * tick);
        if tool_contents(&rt).len() >= expected {
            break;
        }
        sleep(POLL);
    }
    (rt, ui)
}

#[test]
fn opencli_without_the_program_reports_how_to_install_it() {
    let dir = TempDir::new().unwrap();
    let replies = vec![
        reply_with_call("opencli", json!({})),
        reply_with_call("opencli", json!({"args": ["a;b"]})),
        reply_with_call("opencli", json!({"args": ["list"]})),
        text_reply("selesai"),
    ];
    let (rt, ui) = run(&dir, replies, 3);
    let contents = tool_contents(&rt);
    assert_eq!(contents[0], OPENCLI_NEEDS_ARGS);
    assert!(
        contents[1].starts_with("opencli argument error: argument #1 contains the shell token")
    );
    assert!(contents[2].starts_with("opencli unavailable: opencli is not installed on this machine. Install it with: npm install -g @jackwener/opencli"), "{}", contents[2]);
    assert_eq!(rt.state.failed_tool_traces[0].0, "opencli");
    assert!(
        ui.lines()
            .contains(&"🔌 opencli (background): list".to_string())
    );
}

#[test]
fn paperbanana_without_the_repo_points_to_the_builtin_svg_pipeline() {
    let dir = TempDir::new().unwrap();
    let replies = vec![
        reply_with_call("paperbanana", json!({"content": "c"})),
        reply_with_call(
            "paperbanana",
            json!({"content": "enc", "caption": "Figure 1"}),
        ),
        text_reply("selesai"),
    ];
    let (rt, ui) = run(&dir, replies, 2);
    let contents = tool_contents(&rt);
    assert!(contents[0].starts_with("paperbanana request error: caption must not be empty"));
    assert!(
        contents[1]
            .starts_with("paperbanana unavailable: PaperBanana repo is not installed locally."),
        "{}",
        contents[1]
    );
    assert!(contents[1].contains("Do not retry paperbanana."));
    assert!(rt.outputs().is_empty());
    assert!(
        ui.lines()
            .contains(&"🍌 paperbanana (background): figure-1".to_string())
    );
}

#[tokio::test]
async fn opencli_timeout_is_reported_by_the_external_runner() {
    let dir = TempDir::new().unwrap();
    let bin_dir = dir.path().join("bin");
    fs::create_dir_all(&bin_dir).unwrap();
    let binary = bin_dir.join("opencli");
    fs::write(&binary, HANG_SCRIPT).unwrap();
    fs::set_permissions(&binary, fs::Permissions::from_mode(EXECUTABLE)).unwrap();
    let (sender, receiver) = channel();
    let runner = ExternalRunner {
        completions: sender,
        opencli_dirs: vec![bin_dir],
        paperbanana_roots: Vec::new(),
    };
    runner.spawn_opencli(vec!["list".into()], HANG_TIMEOUT_SECS);
    let event = tokio::task::spawn_blocking(move || receiver.recv_timeout(EVENT_WAIT))
        .await
        .unwrap()
        .unwrap();
    let CompletionEvent::Observation(observation) = event else {
        panic!("expected an observation event");
    };
    assert!(
        observation.text.contains("timed out"),
        "{}",
        observation.text
    );
}
