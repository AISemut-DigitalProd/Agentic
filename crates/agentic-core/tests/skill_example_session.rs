use std::fs;
use std::sync::Mutex;

use agentic_core::agent::{LlmPort, ReplyResult, ReplySlot, fill_slot};
use agentic_core::llm::ChatReply;
use agentic_core::settings::AppPaths;
use agentic_core::skills::{
    ALREADY_RECORDING, EMPTY_SCRIPT_RESULT, NO_RECORDING_RUNNING, RecorderPhase, RecorderSession,
    STILL_LEARNING, SkillLibrary, learn_example, parse_script_result,
};
use serde_json::{Value, json};
use tempfile::TempDir;

const SKILL_ANSWER: &str = r#"{"name":"login-dashboard","description":"Sign in","tags":["login"],"steps":["Open the login page","Click Sign in"],"variables":[],"success_check":"The dashboard heading is visible"}"#;

struct FakeLlm(Mutex<Option<ReplyResult>>);

impl LlmPort for FakeLlm {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        if let Some(result) = self.0.lock().unwrap().take() {
            fill_slot(&sink, result);
        }
    }
}

struct SideChannelLlm(Mutex<Option<ReplyResult>>);

impl LlmPort for SideChannelLlm {
    fn start(&self, _messages: Vec<Value>, _sink: ReplySlot) {
        panic!("learning must not stream into the agent panel");
    }

    fn ask_side(&self, _messages: Vec<Value>, sink: ReplySlot) -> bool {
        if let Some(result) = self.0.lock().unwrap().take() {
            fill_slot(&sink, result);
        }
        true
    }
}

fn llm_answering(result: ReplyResult) -> FakeLlm {
    FakeLlm(Mutex::new(Some(result)))
}

fn library() -> (TempDir, SkillLibrary) {
    let dir = TempDir::new().unwrap();
    let paths = AppPaths::at(dir.path());
    let lib = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    (dir, lib)
}

fn script_result() -> Value {
    let session = json!({
        "url": "https://example.test/login",
        "events": [
            {"kind": "click", "selectors": [{"kind": "id", "value": "go"}],
             "label": "Sign in", "url": "https://example.test/login"}
        ]
    });
    Value::String(session.to_string())
}

#[test]
fn phases_move_from_idle_to_recording_to_learning_and_back() {
    let session = RecorderSession::default();
    assert_eq!(session.phase(), RecorderPhase::Idle);
    session.begin().unwrap();
    assert_eq!(session.phase(), RecorderPhase::Recording);
    session.finish_recording(&script_result()).unwrap();
    assert_eq!(session.phase(), RecorderPhase::Learning);
    session.abort();
    assert_eq!(session.phase(), RecorderPhase::Idle);
}

#[test]
fn a_second_start_is_refused_while_recording_or_learning() {
    let session = RecorderSession::default();
    session.begin().unwrap();
    assert_eq!(session.begin().unwrap_err(), ALREADY_RECORDING);
    session.finish_recording(&script_result()).unwrap();
    assert_eq!(session.begin().unwrap_err(), STILL_LEARNING);
}

#[test]
fn stopping_without_a_recording_is_refused() {
    let session = RecorderSession::default();
    let error = session.finish_recording(&script_result()).unwrap_err();
    assert_eq!(error, NO_RECORDING_RUNNING);
    assert_eq!(session.phase(), RecorderPhase::Idle);
}

#[test]
fn an_empty_or_broken_recording_returns_to_idle_with_an_error() {
    let session = RecorderSession::default();
    session.begin().unwrap();
    let error = session.finish_recording(&Value::Null).unwrap_err();
    assert_eq!(error, EMPTY_SCRIPT_RESULT);
    assert_eq!(session.phase(), RecorderPhase::Idle);
    session.begin().unwrap();
    assert!(session.finish_recording(&json!("not json")).is_err());
    assert_eq!(session.phase(), RecorderPhase::Idle);
}

#[test]
fn script_results_without_events_are_rejected() {
    assert!(parse_script_result(&json!("{\"events\":[]}")).is_err());
    assert!(parse_script_result(&script_result()).is_ok());
}

#[test]
fn learning_reports_the_saved_skill_name_and_path() {
    let (_dir, lib) = library();
    let recording = parse_script_result(&script_result()).unwrap();
    let llm = llm_answering(Ok(ChatReply {
        content: SKILL_ANSWER.into(),
        ..ChatReply::default()
    }));
    let learned = learn_example(&llm, &lib, &recording).unwrap();
    assert_eq!(learned.name, "login-dashboard");
    assert!(
        fs::read_to_string(&learned.path)
            .unwrap()
            .contains("dicontohkan")
    );
}

#[test]
fn learning_failures_surface_the_error() {
    let (_dir, lib) = library();
    let recording = parse_script_result(&script_result()).unwrap();
    let llm = llm_answering(Err("offline".into()));
    assert_eq!(
        learn_example(&llm, &lib, &recording).unwrap_err(),
        "offline"
    );
}

#[test]
fn learning_uses_the_side_channel_instead_of_the_agent_stream() {
    let (_dir, lib) = library();
    let recording = parse_script_result(&script_result()).unwrap();
    let llm = SideChannelLlm(Mutex::new(Some(Ok(ChatReply {
        content: SKILL_ANSWER.into(),
        ..ChatReply::default()
    }))));
    assert_eq!(
        learn_example(&llm, &lib, &recording).unwrap().name,
        "login-dashboard"
    );
}

fn page_result(url: &str, label: &str) -> Value {
    let page = json!({
        "url": url,
        "events": [
            {"kind": "click", "selectors": [{"kind": "id", "value": label}],
             "label": label, "url": url}
        ]
    });
    Value::String(page.to_string())
}

#[test]
fn events_carried_across_a_navigation_join_the_final_page() {
    let session = RecorderSession::default();
    session.begin().unwrap();
    session.carry_page_events(&page_result("https://first.test/", "Learn more"));
    session.note_navigation("https://second.test/docs");
    let recording = session
        .finish_recording(&page_result("https://second.test/docs", "Docs"))
        .unwrap();
    assert_eq!(recording.start_url, "https://first.test/");
    let labels: Vec<_> = recording.events.iter().map(|e| e.kind.label()).collect();
    assert_eq!(labels, ["click", "navigate", "click"]);
}

#[test]
fn a_navigation_alone_still_makes_a_usable_recording() {
    let session = RecorderSession::default();
    session.begin().unwrap();
    session.note_navigation("https://second.test/docs");
    let empty_page = Value::String(json!({"url": "", "events": []}).to_string());
    let recording = session.finish_recording(&empty_page).unwrap();
    assert_eq!(recording.events.len(), 1);
    assert_eq!(recording.events[0].value, "https://second.test/docs");
}

#[test]
fn carried_events_are_ignored_outside_a_recording() {
    let session = RecorderSession::default();
    session.note_navigation("https://second.test/docs");
    session.begin().unwrap();
    assert_eq!(
        session.finish_recording(&Value::Null).unwrap_err(),
        EMPTY_SCRIPT_RESULT
    );
}
