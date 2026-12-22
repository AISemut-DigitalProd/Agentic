use std::collections::VecDeque;
use std::fs;
use std::sync::{Arc, Mutex};

use agentic_core::agent::{LlmPort, ReplyResult, ReplySlot, fill_slot};
use agentic_core::llm::ChatReply;
use agentic_core::settings::AppPaths;
use agentic_core::skills::{
    EventKind, Recording, SECRET_PLACEHOLDER, Selector, SelectorKind, SkillLibrary, build_messages,
    learn_from_recording, parse_skill_answer, rank_selectors, redact_value,
};
use serde_json::{Value, json};
use tempfile::TempDir;

const PASSWORD_VALUE: &str = "hunter2-real-password";
const SKILL_ANSWER: &str = r#"{"name":"login-dashboard","description":"Sign in","tags":["login"],"steps":["Open the login page","Type {{username}} into the email field","Type the password","Click Sign in"],"variables":[{"name":"username","description":"Account email"}],"success_check":"The dashboard heading is visible"}"#;

#[derive(Default)]
struct FakeLlm {
    replies: Mutex<VecDeque<ReplyResult>>,
    seen: Mutex<Vec<Vec<Value>>>,
}

impl LlmPort for FakeLlm {
    fn start(&self, messages: Vec<Value>, sink: ReplySlot) {
        self.seen.lock().unwrap().push(messages);
        if let Some(result) = self.replies.lock().unwrap().pop_front() {
            fill_slot(&sink, result);
        }
    }
}

fn fake_with(result: ReplyResult) -> Arc<FakeLlm> {
    let llm = FakeLlm::default();
    llm.replies.lock().unwrap().push_back(result);
    Arc::new(llm)
}

fn answer(content: &str) -> ReplyResult {
    Ok(ChatReply {
        content: content.into(),
        ..ChatReply::default()
    })
}

fn library() -> (TempDir, SkillLibrary) {
    let dir = TempDir::new().unwrap();
    let paths = AppPaths::at(dir.path());
    let lib = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    (dir, lib)
}

fn sample_recording() -> Recording {
    let raw = json!({
        "url": "https://example.test/login",
        "events": [
            {"kind": "type", "selectors": [
                {"kind": "css", "value": "form > input"},
                {"kind": "id", "value": "email"}
            ], "fieldType": "email", "value": "a@b.test", "label": "Email", "url": "https://example.test/login"},
            {"kind": "type", "selectors": [{"kind": "name", "value": "password"}],
             "fieldType": "password", "value": PASSWORD_VALUE, "label": "Password", "url": "https://example.test/login"},
            {"kind": "upload", "selectors": [{"kind": "id", "value": "avatar"}],
             "value": "C:\\fakepath\\photo.png", "label": "Avatar", "url": "https://example.test/login"},
            {"kind": "click", "selectors": [{"kind": "role-text", "value": "button:Sign in"}],
             "label": "Sign in", "url": "https://example.test/login"}
        ]
    });
    Recording::from_json(&raw).unwrap()
}

#[test]
fn password_value_is_redacted_in_the_recording() {
    let recording = sample_recording();
    assert_eq!(recording.events[1].value, SECRET_PLACEHOLDER);
}

#[test]
fn sensitive_flag_redacts_non_password_fields() {
    assert_eq!(redact_value("text", true, "pin-1234"), SECRET_PLACEHOLDER);
    assert_eq!(redact_value("PASSWORD", false, "x"), SECRET_PLACEHOLDER);
    assert_eq!(redact_value("text", false, "plain"), "plain");
}

#[test]
fn selectors_are_ranked_with_id_first() {
    let recording = sample_recording();
    assert_eq!(recording.events[0].selectors[0].kind, SelectorKind::Id);
}

#[test]
fn rank_orders_all_kinds_and_dedups() {
    let make = |kind, value: &str| Selector {
        kind,
        value: value.into(),
    };
    let ranked = rank_selectors(vec![
        make(SelectorKind::Css, "a > b"),
        make(SelectorKind::RoleText, "button:Go"),
        make(SelectorKind::TestId, "go"),
        make(SelectorKind::AriaLabel, "Go"),
        make(SelectorKind::Name, "go"),
        make(SelectorKind::Id, "go"),
        make(SelectorKind::Id, "go"),
    ]);
    let kinds: Vec<SelectorKind> = ranked.iter().map(|selector| selector.kind).collect();
    assert_eq!(
        kinds,
        vec![
            SelectorKind::Id,
            SelectorKind::Name,
            SelectorKind::AriaLabel,
            SelectorKind::TestId
        ]
    );
}

#[test]
fn upload_value_is_reduced_to_the_file_name() {
    let recording = sample_recording();
    assert_eq!(recording.events[2].kind, EventKind::Upload);
    assert_eq!(recording.events[2].value, "photo.png");
}

#[test]
fn recording_without_usable_events_is_rejected() {
    assert!(Recording::from_json(&json!({"events": []})).is_err());
    assert!(Recording::from_json(&json!({"events": [{"kind": "hover"}]})).is_err());
    assert!(Recording::from_json(&json!({})).is_err());
}

#[test]
fn prompt_never_contains_the_password() {
    let messages = build_messages(&sample_recording());
    let text = serde_json::to_string(&messages).unwrap();
    assert!(!text.contains(PASSWORD_VALUE));
    assert!(text.contains(SECRET_PLACEHOLDER));
    assert!(text.contains("id=email"));
}

#[test]
fn parse_rejects_bad_answers() {
    assert!(parse_skill_answer("no json here").is_err());
    assert!(parse_skill_answer(r#"{"steps":["a"]}"#).is_err());
    assert!(parse_skill_answer(r#"{"name":"x","steps":[]}"#).is_err());
}

#[test]
fn parse_reads_variables_and_success_check() {
    let parsed = parse_skill_answer(SKILL_ANSWER).unwrap();
    assert_eq!(parsed.variables[0].name, "username");
    assert_eq!(
        parsed.skill.verification,
        "The dashboard heading is visible"
    );
    assert_eq!(parsed.skill.steps.len(), 4);
}

#[test]
fn learning_saves_a_skill_with_demonstrated_provenance() {
    let (_dir, lib) = library();
    let llm = fake_with(answer(SKILL_ANSWER));
    let path = learn_from_recording(llm.as_ref(), &lib, &sample_recording()).unwrap();
    let saved = fs::read_to_string(path).unwrap();
    assert!(saved.contains("provenance: dicontohkan"));
    assert!(saved.contains("{{username}}"));
    assert!(saved.contains("## Guidance"));
    assert!(saved.contains("never replay blindly"));
    assert!(!saved.contains(PASSWORD_VALUE));
}

#[test]
fn the_model_only_sees_redacted_events() {
    let (_dir, lib) = library();
    let llm = fake_with(answer(SKILL_ANSWER));
    learn_from_recording(llm.as_ref(), &lib, &sample_recording()).unwrap();
    let seen = serde_json::to_string(&llm.seen.lock().unwrap().clone()).unwrap();
    assert!(!seen.contains(PASSWORD_VALUE));
}

#[test]
fn llm_errors_propagate_and_nothing_is_saved() {
    let (_dir, lib) = library();
    let llm = fake_with(Err("offline".into()));
    let error = learn_from_recording(llm.as_ref(), &lib, &sample_recording()).unwrap_err();
    assert_eq!(error, "offline");
    assert!(!lib.dir().exists() || fs::read_dir(lib.dir()).unwrap().next().is_none());
}

#[test]
fn unparsable_model_answers_are_reported() {
    let (_dir, lib) = library();
    let llm = fake_with(answer("sorry, I cannot"));
    assert!(learn_from_recording(llm.as_ref(), &lib, &sample_recording()).is_err());
}
