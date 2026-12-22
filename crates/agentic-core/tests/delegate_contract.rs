#[path = "support/scripted_workers.rs"]
mod scripted_workers;

use agentic_core::delegate::{
    EMPTY_RESPONSE_ERROR, append_output_contract, coerce_schema, parse_output, retry_message,
    run_contracted, validate_output, validate_schema,
};
use scripted_workers::ScriptedWorkers;
use serde_json::{Value, json};

fn schema() -> Value {
    json!({
        "type": "object",
        "required": ["title", "tags"],
        "properties": {
            "title": {"type": "string"},
            "tags": {"type": "array", "items": {"type": "string"}, "maxItems": 2}
        },
        "additionalProperties": false
    })
}

fn brief() -> Vec<Value> {
    vec![json!({"role": "user", "content": "do it"})]
}

#[test]
fn schema_accepts_text_or_object_and_rejects_the_rest() {
    assert!(coerce_schema(&schema()).is_some());
    assert!(coerce_schema(&json!(schema().to_string())).is_some());
    assert!(coerce_schema(&json!("not json")).is_none());
    assert!(coerce_schema(&json!("[1]")).is_none());
    assert!(coerce_schema(&json!(7)).is_none());
}

#[test]
fn contract_is_appended_to_the_last_user_message() {
    let mut messages = brief();
    append_output_contract(&mut messages, &schema());
    let content = messages[0]["content"].as_str().unwrap();
    assert!(content.starts_with("do it"));
    assert!(content.contains("OUTPUT CONTRACT"));
    assert!(content.contains("\"required\""));
}

#[test]
fn parse_strips_fences_and_prose() {
    assert_eq!(
        parse_output("```json\n{\"a\": 1}\n```").unwrap(),
        json!({"a": 1})
    );
    assert_eq!(
        parse_output("Sure: {\"a\": 1} done").unwrap(),
        json!({"a": 1})
    );
    assert_eq!(parse_output("[1, 2]").unwrap(), json!([1, 2]));
    assert_eq!(parse_output("   ").unwrap_err(), EMPTY_RESPONSE_ERROR);
    assert!(
        parse_output("no json here")
            .unwrap_err()
            .starts_with("Response is not valid JSON")
    );
}

#[test]
fn validation_reports_paths() {
    let bad = json!({"title": 3, "tags": ["a", 1, "c"], "extra": true});
    let errors = validate_schema(&bad, &schema());
    assert!(errors.contains(&"$.title: expected type string".to_string()));
    assert!(errors.contains(&"$.tags[1]: expected type string".to_string()));
    assert!(errors.contains(&"$.tags: expected at most 2 items".to_string()));
    assert!(errors.iter().any(|e| e.starts_with("$.extra")));
    let missing = validate_schema(&json!({}), &schema());
    assert_eq!(missing.len(), 2);
}

#[test]
fn errors_are_capped_at_ten() {
    let many = json!({"type": "array", "items": {"type": "string"}});
    let value = Value::Array(vec![json!(1); 40]);
    assert_eq!(validate_schema(&value, &many).len(), 10);
}

#[test]
fn retry_message_quotes_errors_without_the_schema() {
    let message = retry_message(&["$.title: expected type string".to_string()]);
    assert!(message.contains("- $.title: expected type string"));
    assert!(!message.contains("\"properties\""));
    assert!(message.contains("ONLY the corrected JSON"));
}

#[tokio::test]
async fn valid_first_reply_needs_no_retry() {
    let workers = ScriptedWorkers::replying(&["{\"title\": \"t\", \"tags\": []}"]);
    let value = run_contracted(&workers, Vec::new(), brief(), &schema())
        .await
        .unwrap();
    assert_eq!(value["title"], "t");
    assert_eq!(workers.calls(), 1);
}

#[tokio::test]
async fn invalid_reply_is_retried_exactly_once_with_the_error() {
    let workers = ScriptedWorkers::replying(&[
        "{\"title\": 5, \"tags\": []}",
        "{\"title\": \"ok\", \"tags\": []}",
    ]);
    let value = run_contracted(&workers, Vec::new(), brief(), &schema())
        .await
        .unwrap();
    assert_eq!(value["title"], "ok");
    let seen = workers.seen.lock().unwrap();
    let retry = seen[1].last().unwrap()["content"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(retry.contains("$.title: expected type string"));
    assert_eq!(seen[1].len(), 3);
}

#[tokio::test]
async fn second_failure_is_final() {
    let workers =
        ScriptedWorkers::replying(&["nope", "still nope", "{\"title\": \"late\", \"tags\": []}"]);
    let errors = run_contracted(&workers, Vec::new(), brief(), &schema())
        .await
        .unwrap_err();
    assert!(errors[0].starts_with("Response is not valid JSON"));
    assert_eq!(workers.calls(), 2);
}

#[tokio::test]
async fn worker_failure_is_not_retried() {
    let workers = ScriptedWorkers::replying(&[]);
    let errors = run_contracted(&workers, Vec::new(), brief(), &schema())
        .await
        .unwrap_err();
    assert_eq!(errors, vec!["script exhausted".to_string()]);
    assert!(validate_output("{\"title\": \"t\", \"tags\": []}", &schema()).is_ok());
}
