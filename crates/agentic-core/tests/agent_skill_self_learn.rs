#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/skill_support.rs"]
mod skill_support;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use std::fs;

use agentic_core::llm::ChatReply;
use replies::text_reply;
use serde_json::json;
use skill_support::library;
use stub_runtime::run_task;

const RUN_LENGTH: usize = 6;
const LONG_TICKS: usize = 60;
const LEARNED_MARKER: &str = "Reusable procedure from a completed run";

fn done_reply() -> ChatReply {
    text_reply("{\"action\":\"done\",\"summary\":\"ok\"}")
}

fn run_actions(task: &str, actions: Vec<serde_json::Value>) -> Vec<String> {
    let (_dir, lib) = library();
    let mut replies: Vec<ChatReply> = actions
        .iter()
        .map(|action| text_reply(&action.to_string()))
        .collect();
    replies.push(done_reply());
    let skills = lib.clone();
    run_task(task, replies, LONG_TICKS, |rt| rt.with_skills(skills));
    fs::read_dir(lib.dir())
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|entry| fs::read_to_string(entry.path()).ok())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn a_research_only_run_does_not_draft_a_skill() {
    let searches = (0..RUN_LENGTH)
        .map(|n| json!({"action": "web_search", "query": format!("kurs usd idr {n}")}))
        .collect();
    let saved = run_actions("Kurs USD hari ini", searches);
    assert!(saved.iter().all(|text| !text.contains(LEARNED_MARKER)));
}

#[test]
fn a_drafted_skill_lists_the_steps_that_ran() {
    let mut actions = vec![json!({"action": "probe", "selector": "#rapikan"})];
    actions.extend(
        (1..RUN_LENGTH)
            .map(|n| json!({"action": "probe", "n": n, "why": format!("Rapikan bagian {n}")})),
    );
    let saved = run_actions("Rapikan laporan", actions);
    let draft = saved
        .iter()
        .find(|text| text.contains(LEARNED_MARKER))
        .expect("a learned skill draft");
    assert!(draft.contains("1. probe: #rapikan"));
    assert!(draft.contains("Rapikan bagian 1 (probe)"));
    assert!(!draft.contains("Repeat the verified sequence"));
}
