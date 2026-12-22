use std::sync::Mutex;

use agentic_core::clarify::{
    ClarifyFuture, ClarifyPort, ClarifyQuestion, ClarifyReply, MAX_CHOICES, MAX_QUESTIONS,
    RECOMMENDED_LABEL, TIMEOUT_NOTICE, clean_choices, decorate_choices, normalize_batch,
    parse_multi_select, run_clarify, strip_recommended,
};
use serde_json::json;

struct ScriptedUser {
    replies: Mutex<Vec<ClarifyReply>>,
    asked: Mutex<usize>,
}

impl ScriptedUser {
    fn new(mut replies: Vec<ClarifyReply>) -> Self {
        replies.reverse();
        Self {
            replies: Mutex::new(replies),
            asked: Mutex::new(0),
        }
    }

    fn asked(&self) -> usize {
        *self.asked.lock().unwrap()
    }
}

impl ClarifyPort for ScriptedUser {
    fn ask(&self, _question: &ClarifyQuestion) -> ClarifyFuture {
        *self.asked.lock().unwrap() += 1;
        let reply = self
            .replies
            .lock()
            .unwrap()
            .pop()
            .unwrap_or(ClarifyReply::TimedOut);
        Box::pin(async move { reply })
    }
}

#[test]
fn choices_are_flattened_and_capped() {
    let raw = json!(["a", {"label": "b"}, {"description": "c"}, {"text": "d"}, "e"]);
    let cleaned = clean_choices(&raw).unwrap();
    assert_eq!(cleaned, vec!["a", "b", "c", "d"]);
    assert_eq!(cleaned.len(), MAX_CHOICES);
}

#[test]
fn choices_must_be_a_list() {
    assert!(clean_choices(&json!("nope")).is_err());
    assert!(clean_choices(&json!(null)).unwrap().is_empty());
}

#[test]
fn first_choice_is_recommended_once() {
    let choices = vec!["x".to_string(), "y".to_string()];
    let decorated = decorate_choices(&choices);
    assert_eq!(decorated[0], format!("x {RECOMMENDED_LABEL}"));
    assert_eq!(decorate_choices(&decorated), decorated);
}

#[test]
fn lone_choice_is_not_decorated() {
    let choices = vec!["only".to_string()];
    assert_eq!(decorate_choices(&choices), choices);
}

#[test]
fn recommended_label_is_stripped() {
    assert_eq!(strip_recommended(&format!("x {RECOMMENDED_LABEL}")), "x");
    assert_eq!(strip_recommended("  plain "), "plain");
}

#[test]
fn multi_select_needs_choices() {
    let without = normalize_batch(&json!({"question": "q", "multi_select": true})).unwrap();
    assert!(!without[0].multi_select);
    let with =
        normalize_batch(&json!({"question": "q", "choices": ["a"], "multi_select": true})).unwrap();
    assert!(with[0].multi_select);
}

#[test]
fn multi_select_parses_json_or_commas() {
    assert_eq!(parse_multi_select(r#"["a","b"]"#), vec!["a", "b"]);
    assert_eq!(parse_multi_select("a, b ,"), vec!["a", "b"]);
}

#[test]
fn batch_validation_errors() {
    assert!(normalize_batch(&json!({"question": "  "})).is_err());
    assert!(normalize_batch(&json!({"questions": []})).is_err());
    assert!(normalize_batch(&json!({"questions": "x"})).is_err());
    assert!(normalize_batch(&json!({"question": "q", "choices": "x"})).is_err());
    let many: Vec<_> = (0..=MAX_QUESTIONS)
        .map(|n| json!({"question": format!("q{n}")}))
        .collect();
    assert!(normalize_batch(&json!({"questions": many})).is_err());
}

#[test]
fn batch_assigns_question_ids() {
    let batch =
        normalize_batch(&json!({"questions": ["one", {"question": "two", "id": "k"}]})).unwrap();
    assert_eq!(batch[0].qid, "q0");
    assert_eq!(batch[1].qid, "q1");
    assert_eq!(batch[1].id.as_deref(), Some("k"));
}

#[tokio::test]
async fn result_shape_strips_recommended() {
    let batch =
        normalize_batch(&json!({"question": "pick", "choices": ["a", "b"], "id": "p"})).unwrap();
    let user = ScriptedUser::new(vec![ClarifyReply::Text(format!("a {RECOMMENDED_LABEL}"))]);
    let result = run_clarify(&user, &batch).await;
    let entry = &result["responses"][0];
    assert_eq!(entry["user_response"], "a");
    assert_eq!(entry["id"], "p");
    assert_eq!(entry["choices_offered"], json!(["a", "b"]));
    assert!(result.get("timed_out").is_none());
}

#[tokio::test]
async fn multi_select_returns_a_list() {
    let batch =
        normalize_batch(&json!({"question": "q", "choices": ["a", "b"], "multi_select": true}))
            .unwrap();
    let user = ScriptedUser::new(vec![ClarifyReply::Picks(vec!["a".into(), "b".into()])]);
    let result = run_clarify(&user, &batch).await;
    assert_eq!(result["responses"][0]["user_response"], json!(["a", "b"]));
}

#[tokio::test]
async fn timeout_aborts_remaining_questions() {
    let batch = normalize_batch(&json!({"questions": ["one", "two", "three"]})).unwrap();
    let user = ScriptedUser::new(vec![ClarifyReply::Text("x".into()), ClarifyReply::TimedOut]);
    let result = run_clarify(&user, &batch).await;
    assert_eq!(user.asked(), 2);
    assert_eq!(result["responses"][0]["user_response"], "x");
    assert_eq!(result["responses"][2]["user_response"], "");
    assert_eq!(result["timed_out"], true);
    assert_eq!(result["notice"], TIMEOUT_NOTICE);
}
