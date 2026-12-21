#![allow(dead_code)]
#[path = "support/completion_runtime.rs"]
mod completion_runtime;
#[path = "support/fakes.rs"]
mod fakes;
#[path = "support/null_ui.rs"]
mod null_ui;
#[path = "support/replies.rs"]
mod replies;

use std::time::Duration;

use agentic_core::agent::{CompletionEvent, Observation};
use completion_runtime::{started, started_with};
use fakes::Script;
use replies::text_reply;
use serde_json::json;

const CLICK_WAIT: Duration = Duration::from_millis(1100);
const IMAGE_URL: &str = "data:image/png;base64,AAAA";

#[test]
fn completion_waits_until_not_before() {
    let (mut rt, probe, sender, now) = started("click");
    let due = now + CLICK_WAIT;
    let observation = Observation::new("Hasil aksi click: clicked e1", due);
    sender
        .send(CompletionEvent::Observation(observation))
        .unwrap();
    rt.tick(now);
    let last = rt.state.messages.last().unwrap();
    assert_eq!(last["role"], "tool");
    assert_eq!(last["content"], "Hasil aksi click: clicked e1");
    assert_eq!(rt.state.pending_at, Some(due));
    assert_eq!(probe.executed_actions(), ["click"]);
    rt.tick(now);
    assert_eq!(probe.llm_start_count(), 1);
    rt.tick(due);
    assert_eq!(probe.llm_start_count(), 2);
}

#[test]
fn image_attachment_follows_tool_message() {
    let (mut rt, _probe, sender, now) = started("screenshot");
    let image = json!({"type": "image_url", "image_url": {"url": IMAGE_URL}});
    let observation = Observation::new("Screenshot", now).with_attachment(image);
    sender
        .send(CompletionEvent::Observation(observation))
        .unwrap();
    rt.tick(now);
    let count = rt.state.messages.len();
    let tool = &rt.state.messages[count - 2];
    let user = &rt.state.messages[count - 1];
    assert_eq!(tool["role"], "tool");
    assert_eq!(user["role"], "user");
    assert_eq!(user["content"][0]["image_url"]["url"], IMAGE_URL);
}

#[test]
fn completion_after_stop_is_ignored() {
    let (mut rt, _probe, sender, now) = started("click");
    rt.stop();
    let before = rt.state.messages.len();
    let observation = Observation::new("late", now);
    sender
        .send(CompletionEvent::Observation(observation))
        .unwrap();
    rt.tick(now);
    assert_eq!(rt.state.messages.len(), before);
    assert!(!rt.state.running);
}

#[test]
fn verified_observation_marks_the_run() {
    let (mut rt, _probe, sender, now) = started("assert");
    let observation = Observation::new("assert(“x”) = true", now).verified(true);
    sender
        .send(CompletionEvent::Observation(observation))
        .unwrap();
    rt.tick(now);
    assert!(rt.state.verified);
}

#[test]
fn page_mutating_actions_mark_state_changed() {
    let (rt, _probe, _sender, _now) = started("click");
    assert!(rt.state.state_changed);
    let (rt, _probe, _sender, _now) = started("scroll");
    assert!(!rt.state.state_changed);
}

#[test]
fn text_json_action_observation_is_a_user_message() {
    let reply = text_reply("{\"action\":\"click\",\"ref\":\"e1\"}");
    let (mut rt, _probe, sender, now) = started_with("click", Script::Repeat(reply));
    let observation = Observation::new("Hasil aksi click: clicked e1", now);
    sender
        .send(CompletionEvent::Observation(observation))
        .unwrap();
    rt.tick(now);
    assert_eq!(rt.state.messages.last().unwrap()["role"], "user");
}
