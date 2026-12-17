#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::fs;
use std::sync::mpsc::channel;
use std::thread::sleep;
use std::time::{Duration, Instant};

use agentic_core::agent::{AgentRuntime, FIBO_UNAVAILABLE};
use agentic_core::approval::Approvals;
use agentic_core::fibo::{FiboAccess, FiboProvider, FiboRunner};
use agentic_core::files::FileTools;
use agentic_core::settings::AppPaths;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use stub_ports::{PageStub, QueueLlm, Runtime, tool_contents};
use tempfile::TempDir;
use wiremock::matchers::{header, method};
use wiremock::{Mock, MockServer, ResponseTemplate};

const STEP: Duration = Duration::from_millis(500);
const POLL: Duration = Duration::from_millis(10);
const TICKS: u32 = 300;

fn run(
    tokio: &tokio::runtime::Runtime,
    dir: &TempDir,
    access: Option<FiboAccess>,
) -> (Runtime, RecordingUi) {
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    llm.0.lock().unwrap().extend([
        reply_with_call("fibo", json!({"prompt": "a red fox", "name": "Fox"})),
        text_reply("selesai"),
    ]);
    let (sender, receiver) = channel();
    let runner = FiboRunner {
        http: reqwest::Client::new(),
        access,
        handle: tokio.handle().clone(),
        completions: sender,
    };
    let mut rt = AgentRuntime::new(PageStub, llm, ui.clone(), receiver)
        .with_approvals(Approvals {
            auto_allow: true,
            ..Approvals::default()
        })
        .with_files(FileTools::new(&AppPaths::at(dir.path()), dir.path()))
        .with_fibo(runner);
    let start = Instant::now();
    rt.start("SYS", "gambar rubah", start);
    for tick in 0..TICKS {
        rt.tick(start + STEP * tick);
        if tool_contents(&rt).len() == 1 {
            break;
        }
        sleep(POLL);
    }
    (rt, ui)
}

#[test]
fn without_a_key_fibo_saves_a_schema_only_card_with_no_image_url() {
    let tokio = tokio::runtime::Runtime::new().unwrap();
    let dir = TempDir::new().unwrap();
    let (rt, ui) = run(&tokio, &dir, None);
    let observation = &tool_contents(&rt)[0];
    assert!(observation.starts_with("fibo OK (schema-only): structured FIBO prompt saved; card 'Fox' v1 updated in Output Pane. image_url=none. note=No FIBO API key found"), "{observation}");
    let output = &rt.outputs()[0];
    assert_eq!(
        (output.kind.as_str(), output.slug.as_str()),
        ("image", "fox")
    );
    assert!(
        fs::read_to_string(&output.path)
            .unwrap()
            .contains("Schema-only preview")
    );
    assert!(rt.state.verified);
    assert_eq!(rt.state.succeeded_tool_names, ["fibo"]);
    assert!(
        ui.lines()
            .contains(&"🎨 fibo (background): fox".to_string())
    );
}

fn access(server: &MockServer) -> FiboAccess {
    FiboAccess {
        provider: FiboProvider::Fal,
        token: "k".into(),
        endpoint: server.uri(),
    }
}

#[test]
fn a_provider_image_url_is_reported_only_when_the_provider_succeeds() {
    let tokio = tokio::runtime::Runtime::new().unwrap();
    let server = tokio.block_on(MockServer::start());
    let ok = ResponseTemplate::new(200)
        .set_body_json(json!({"images": [{"url": "https://cdn.fal/fox.png"}]}));
    tokio.block_on(
        Mock::given(method("POST"))
            .and(header("Authorization", "Key k"))
            .respond_with(ok)
            .mount(&server),
    );
    let dir = TempDir::new().unwrap();
    let (rt, _) = run(&tokio, &dir, Some(access(&server)));
    assert!(tool_contents(&rt)[0].starts_with("fibo OK (fal): structured FIBO prompt saved; card 'Fox' v1 updated in Output Pane. image_url=https://cdn.fal/fox.png. note=FIBO image generated via fal."));
    tokio.block_on(server.reset());
    tokio.block_on(
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(500).set_body_string("boom"))
            .mount(&server),
    );
    let (failed, _) = run(&tokio, &TempDir::new().unwrap(), Some(access(&server)));
    let observation = &tool_contents(&failed)[0];
    assert!(
        observation.starts_with(
            "fibo error: FIBO provider request failed (500 Internal Server Error): boom"
        ),
        "{observation}"
    );
    assert!(failed.outputs().is_empty());
    assert_eq!(failed.state.failed_tool_traces[0].0, "fibo");
}

#[test]
fn fibo_without_a_runner_reports_it_is_unavailable() {
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    llm.0.lock().unwrap().extend([
        reply_with_call("fibo", json!({"prompt": "x"})),
        text_reply("ok"),
    ]);
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(PageStub, llm, ui, receiver).with_approvals(Approvals {
        auto_allow: true,
        ..Approvals::default()
    });
    let start = Instant::now();
    rt.start("SYS", "x", start);
    for tick in 0..8 {
        rt.tick(start + STEP * 4 * tick);
    }
    assert_eq!(tool_contents(&rt)[0], FIBO_UNAVAILABLE);
}
