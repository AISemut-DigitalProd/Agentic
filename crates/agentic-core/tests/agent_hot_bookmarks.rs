#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;

use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, BOOKMARKS_UNAVAILABLE, PageView,
};
use agentic_core::hot_bookmarks::HotBookmarks;
use agentic_core::llm::ChatReply;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::{Value, json};
use stub_ports::{QueueLlm, Runtime, tool_contents};
use tempfile::TempDir;

const STEP: Duration = Duration::from_secs(2);
const TICKS: u32 = 12;

struct OnPage;

impl ActionExecutor for OnPage {
    fn execute(&mut self, _action: &Value) -> ActionOutcome {
        ActionOutcome::Continue {
            observation: "page".into(),
        }
    }

    fn page_view(&self) -> Option<PageView> {
        Some(PageView {
            tab_id: 1,
            url: "https://docs.rs/serde".into(),
            host: "docs.rs".into(),
        })
    }
}

fn run(bookmarks: Option<HotBookmarks>, replies: Vec<ChatReply>) -> (Runtime<OnPage>, RecordingUi) {
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    llm.0.lock().unwrap().extend(replies);
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(OnPage, llm, ui.clone(), receiver);
    if let Some(bookmarks) = bookmarks {
        rt = rt.with_hot_bookmarks(bookmarks);
    }
    let start = Instant::now();
    rt.start("SYS", "simpan", start);
    for tick in 0..TICKS {
        rt.tick(start + STEP * tick);
    }
    (rt, ui)
}

#[test]
fn hot_bookmark_add_saves_the_active_page_and_lists_categories() {
    let dir = TempDir::new().unwrap();
    let store = HotBookmarks::at(dir.path().join("hotbookmarks.json"));
    let replies = vec![
        reply_with_call("hot_bookmark_add", json!({})),
        reply_with_call("hot_bookmark_add", json!({"url": "javascript:x"})),
        reply_with_call("hot_bookmark_categories", json!({})),
        text_reply("selesai"),
    ];
    let (rt, ui) = run(Some(store.clone()), replies);
    let contents = tool_contents(&rt);
    assert_eq!(contents[0], "🔥 Hot Bookmark: saved https://docs.rs/serde");
    assert_eq!(contents[1], "Hot Bookmark: URL rejected (need http/https).");
    assert_eq!(
        contents[2],
        "Hot Bookmark categories:\nFavorites (1): favorites"
    );
    assert_eq!(store.load().categories[0].items[0].title, "docs.rs");
    assert!(ui.lines().contains(&contents[0]));
}

#[test]
fn hot_bookmarks_without_storage_report_it() {
    let (rt, _) = run(
        None,
        vec![
            reply_with_call("hot_bookmark_categories", json!({})),
            text_reply("ok"),
        ],
    );
    assert_eq!(tool_contents(&rt)[0], BOOKMARKS_UNAVAILABLE);
}
