use agentic_core::llm::{INVALID_ARGUMENTS_KEY, parse_message_tool_calls, repair_json};
use serde_json::{Value, json};

struct Case {
    name: &'static str,
    raw: &'static str,
    expected: Value,
}

fn cases() -> Vec<Case> {
    vec![
        Case {
            name: "trailing comma in object",
            raw: r#"{"ref": "e1", }"#,
            expected: json!({"ref": "e1"}),
        },
        Case {
            name: "trailing comma in array",
            raw: r#"{"items": [1, 2, ]}"#,
            expected: json!({"items": [1, 2]}),
        },
        Case {
            name: "single quotes",
            raw: "{'ref': 'e1'}",
            expected: json!({"ref": "e1"}),
        },
        Case {
            name: "apostrophe inside single quotes",
            raw: r"{'text': 'it\'s'}",
            expected: json!({"text": "it's"}),
        },
        Case {
            name: "double quote inside single quotes",
            raw: r#"{'text': 'say "hi"'}"#,
            expected: json!({"text": "say \"hi\""}),
        },
        Case {
            name: "unquoted keys",
            raw: r#"{ref: "e1", max_items: 3}"#,
            expected: json!({"ref": "e1", "max_items": 3}),
        },
        Case {
            name: "missing closing brace",
            raw: r#"{"ref": "e1""#,
            expected: json!({"ref": "e1"}),
        },
        Case {
            name: "truncated inside string",
            raw: r#"{"ref": "e1"#,
            expected: json!({"ref": "e1"}),
        },
        Case {
            name: "truncated nested",
            raw: r#"{"a": {"b": [1, 2"#,
            expected: json!({"a": {"b": [1, 2]}}),
        },
        Case {
            name: "dangling comma at end",
            raw: r#"{"a": 1,"#,
            expected: json!({"a": 1}),
        },
        Case {
            name: "dangling colon at end",
            raw: r#"{"a": 1, "b":"#,
            expected: json!({"a": 1, "b": null}),
        },
        Case {
            name: "json code fence",
            raw: "```json\n{\"ref\": \"e1\"}\n```",
            expected: json!({"ref": "e1"}),
        },
        Case {
            name: "bare code fence with prose",
            raw: "```\n{\"ref\": \"e1\"}\n```",
            expected: json!({"ref": "e1"}),
        },
        Case {
            name: "raw newline in string",
            raw: "{\"text\": \"a\nb\"}",
            expected: json!({"text": "a\nb"}),
        },
        Case {
            name: "combined damage",
            raw: "```json\n{'ref': 'e1', items: [1, 2,],",
            expected: json!({"ref": "e1", "items": [1, 2]}),
        },
    ]
}

#[test]
fn lenient_repair_recovers_common_model_damage() {
    for case in cases() {
        assert_eq!(repair_json(case.raw), Some(case.expected), "{}", case.name);
    }
}

#[test]
fn unrecoverable_text_is_not_repaired() {
    for raw in ["click on e1", "", "   ", "{]]]"] {
        assert_ne!(repair_json(raw), Some(json!({"ref": "e1"})), "{raw}");
    }
    assert_eq!(repair_json("click on e1"), None);
}

#[test]
fn tool_call_arguments_are_repaired_before_being_flagged() {
    for case in cases() {
        let message =
            json!({"tool_calls": [{"function": {"name": "click", "arguments": case.raw}}]});
        let arguments = &parse_message_tool_calls(&message)[0].arguments;
        assert_eq!(arguments, &case.expected, "{}", case.name);
    }
}

#[test]
fn hopeless_arguments_are_still_flagged() {
    let message =
        json!({"tool_calls": [{"function": {"name": "click", "arguments": "click on e1"}}]});
    let arguments = &parse_message_tool_calls(&message)[0].arguments;
    assert!(arguments[INVALID_ARGUMENTS_KEY].is_string());
}

#[test]
fn repair_that_yields_a_non_object_is_flagged() {
    let message = json!({"tool_calls": [{"function": {"name": "click", "arguments": "[1, 2,]"}}]});
    let arguments = &parse_message_tool_calls(&message)[0].arguments;
    assert!(arguments[INVALID_ARGUMENTS_KEY].is_string());
}
