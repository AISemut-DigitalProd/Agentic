#![allow(dead_code)]

use std::fs;
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::Instant;

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, PageView, ReplayRecorder, StepCapture,
};
use agentic_core::approval::Approvals;
use agentic_core::checkpoint::ShadowCheckpoints;
use agentic_core::llm::ChatReply;
use agentic_core::replay::{ReplayStore, Thumbnailer};
use serde_json::{Value, json};

use super::file_support::FileSandbox;
use super::recording_ui::RecordingUi;
use super::replies::reply_with_call;
use super::shadow_support::FakeGit;
use super::stub_ports::QueueLlm;

pub const TICKS: usize = 40;
pub const RUN_ID: &str = "adhoc";
pub const PAGE_URL: &str = "https://example.org/form";
pub const ORIGINAL: &str = "old";
pub const REWRITTEN: &str = "new";
pub const FAKE_PNG: &[u8] = b"png";
pub const FAKE_JPEG: &[u8] = b"jpeg";
pub const INSTRUCTION: &str = "Carry on from here";
pub const SHADOW_DIR: &str = "shadow";

pub struct ViewExecutor;

impl ActionExecutor for ViewExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        ActionOutcome::Continue {
            observation: format!("page {}", action["action"]),
        }
    }

    fn page_view(&self) -> Option<PageView> {
        Some(PageView {
            tab_id: 1,
            url: PAGE_URL.into(),
            host: "example.org".into(),
        })
    }
}

pub struct FixedCapture(Option<Vec<u8>>);

impl StepCapture for FixedCapture {
    fn screenshot_png(&self) -> Option<Vec<u8>> {
        self.0.clone()
    }
}

pub struct FixedThumbnailer;

impl Thumbnailer for FixedThumbnailer {
    fn jpeg_thumbnail(&self, _image: &[u8], _max_width: u32) -> Option<Vec<u8>> {
        Some(FAKE_JPEG.to_vec())
    }
}

pub struct Setup {
    pub sandbox: FileSandbox,
    pub store: ReplayStore,
}

pub fn recorder(store: &ReplayStore, png: Option<&[u8]>) -> ReplayRecorder {
    ReplayRecorder::new(
        store.clone(),
        Arc::new(FixedThumbnailer),
        Arc::new(FixedCapture(png.map(<[u8]>::to_vec))),
    )
}

pub fn shadow_for(sandbox: &FileSandbox) -> ShadowCheckpoints {
    ShadowCheckpoints::new(
        sandbox.dir.path().join(SHADOW_DIR),
        sandbox.tools.workspace.clone(),
        Box::new(FakeGit::default()),
    )
}

pub fn run(replies: Vec<ChatReply>, png: Option<&[u8]>, with_shadow: bool) -> Setup {
    let sandbox = FileSandbox::new();
    fs::create_dir_all(&sandbox.tools.workspace).unwrap();
    fs::write(sandbox.tools.workspace.join("a.txt"), ORIGINAL).unwrap();
    let store = ReplayStore::at(sandbox.dir.path().join("replay"));
    let llm = QueueLlm::default();
    llm.0.lock().unwrap().extend(replies);
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(ViewExecutor, llm, RecordingUi::default(), receiver)
        .with_files(sandbox.tools.clone())
        .with_replay(recorder(&store, png))
        .with_approvals(Approvals {
            auto_allow: true,
            ..Approvals::default()
        });
    if with_shadow {
        rt = rt.with_shadow(Arc::new(shadow_for(&sandbox)));
    }
    let now = Instant::now();
    rt.start("SYS", "task", now);
    for _ in 0..TICKS {
        rt.tick(now);
    }
    Setup { sandbox, store }
}

pub fn write_call(path: &str, content: &str) -> ChatReply {
    reply_with_call("write_file", json!({"path": path, "content": content}))
}

pub fn done_call() -> ChatReply {
    reply_with_call("done", json!({"summary": "finished"}))
}

pub fn click_call(label: &str) -> ChatReply {
    reply_with_call("click", json!({"label": label}))
}
