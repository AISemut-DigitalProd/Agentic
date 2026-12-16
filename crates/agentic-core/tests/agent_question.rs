use agentic_core::agent::{MAX_CHOICE_CHARS, MAX_CHOICES, Question};
use serde_json::json;

#[test]
fn parses_question_without_choices() {
    let question = Question::from_action(&json!({"question": "Continue?"})).unwrap();
    assert_eq!(question.text, "Continue?");
    assert!(question.choices.is_empty());
}

#[test]
fn treats_null_choices_as_missing() {
    let question =
        Question::from_action(&json!({"question": "Continue?", "choices": null})).unwrap();
    assert!(question.choices.is_empty());
}

#[test]
fn trims_question_and_deduplicates_trimmed_choices() {
    let question = Question::from_action(&json!({
        "question": "  Pick one  ",
        "choices": ["  A  ", "B", "A", " B "]
    }))
    .unwrap();
    assert_eq!(question.text, "Pick one");
    assert_eq!(question.choices, ["A", "B"]);
}

#[test]
fn rejects_missing_empty_or_non_string_question() {
    assert!(Question::from_action(&json!({})).is_none());
    assert!(Question::from_action(&json!({"question": "   "})).is_none());
    assert!(Question::from_action(&json!({"question": 42})).is_none());
}

#[test]
fn rejects_invalid_choice_collections() {
    assert!(Question::from_action(&json!({"question": "Pick", "choices": "A"})).is_none());
    assert!(Question::from_action(&json!({"question": "Pick", "choices": ["A", 2]})).is_none());
    assert!(Question::from_action(&json!({"question": "Pick", "choices": ["A", "  "]})).is_none());
}

#[test]
fn stops_at_five_choices() {
    let five = json!({"question": "Pick", "choices": ["1", "2", "3", "4", "5"]});
    assert_eq!(
        Question::from_action(&five).unwrap().choices.len(),
        MAX_CHOICES
    );
    let six = json!({"question": "Pick", "choices": ["1", "2", "3", "4", "5", "6"]});
    assert!(Question::from_action(&six).is_none());
}

#[test]
fn rejects_oversized_choices() {
    let choice = "x".repeat(MAX_CHOICE_CHARS + 1);
    assert!(Question::from_action(&json!({"question": "Pick", "choices": [choice]})).is_none());
}
