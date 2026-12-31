use agentic_core::approval::Risk;
use agentic_core::tool_registry::{ArgKind, ToolSource, ToolSpec, repair_arguments, validate};
use serde_json::{Value, json};

fn spec() -> ToolSpec {
    ToolSpec::new("sample", ToolSource::Agent, Risk::Read)
        .require(["path".to_string()])
        .with_kind("path", ArgKind::String)
        .with_kind("limit", ArgKind::Integer)
        .with_kind("ratio", ArgKind::Number)
        .with_kind("recursive", ArgKind::Boolean)
        .with_kind("items", ArgKind::Array)
        .with_kind("options", ArgKind::Object)
        .with_kind("max_items", ArgKind::Integer)
}

struct Case {
    name: &'static str,
    input: Value,
    expected: Value,
}

#[test]
fn arguments_are_coerced_to_the_declared_kinds() {
    let cases = [
        Case {
            name: "string integer",
            input: json!({"path": "a", "limit": "5"}),
            expected: json!({"path": "a", "limit": 5}),
        },
        Case {
            name: "padded string integer",
            input: json!({"path": "a", "limit": " 12 "}),
            expected: json!({"path": "a", "limit": 12}),
        },
        Case {
            name: "whole float integer",
            input: json!({"path": "a", "limit": 3.0}),
            expected: json!({"path": "a", "limit": 3}),
        },
        Case {
            name: "string number",
            input: json!({"path": "a", "ratio": "0.5"}),
            expected: json!({"path": "a", "ratio": 0.5}),
        },
        Case {
            name: "string booleans",
            input: json!({"path": "a", "recursive": "True"}),
            expected: json!({"path": "a", "recursive": true}),
        },
        Case {
            name: "false string",
            input: json!({"path": "a", "recursive": " false"}),
            expected: json!({"path": "a", "recursive": false}),
        },
        Case {
            name: "stringified array",
            input: json!({"path": "a", "items": "[1, 2, 3]"}),
            expected: json!({"path": "a", "items": [1, 2, 3]}),
        },
        Case {
            name: "stringified sloppy array",
            input: json!({"path": "a", "items": "['x', 'y',]"}),
            expected: json!({"path": "a", "items": ["x", "y"]}),
        },
        Case {
            name: "stringified object",
            input: json!({"path": "a", "options": "{\"depth\": 2}"}),
            expected: json!({"path": "a", "options": {"depth": 2}}),
        },
        Case {
            name: "number to string",
            input: json!({"path": 42}),
            expected: json!({"path": "42"}),
        },
        Case {
            name: "padded key",
            input: json!({" path ": "a"}),
            expected: json!({"path": "a"}),
        },
        Case {
            name: "camel case alias",
            input: json!({"path": "a", "maxItems": 4}),
            expected: json!({"path": "a", "max_items": 4}),
        },
        Case {
            name: "snake case alias coerced",
            input: json!({"path": "a", "Max-Items": "4"}),
            expected: json!({"path": "a", "max_items": 4}),
        },
        Case {
            name: "alias skipped when canonical present",
            input: json!({"path": "a", "max_items": 1, "maxItems": 4}),
            expected: json!({"path": "a", "max_items": 1, "maxItems": 4}),
        },
        Case {
            name: "unknown key untouched",
            input: json!({"path": "a", "mystery": "7"}),
            expected: json!({"path": "a", "mystery": "7"}),
        },
        Case {
            name: "valid input unchanged",
            input: json!({"path": "a", "limit": 2, "recursive": true}),
            expected: json!({"path": "a", "limit": 2, "recursive": true}),
        },
    ];
    for case in cases {
        assert_eq!(
            repair_arguments(&spec(), &case.input),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[test]
fn ambiguous_aliases_are_not_renamed() {
    let spec = ToolSpec::new("sample", ToolSource::Agent, Risk::Read)
        .with_kind("max_items", ArgKind::Integer)
        .with_kind("maxitems", ArgKind::Integer);
    let input = json!({"maxItems": 4});
    assert_eq!(repair_arguments(&spec, &input), input);
}

#[test]
fn repaired_arguments_pass_validation() {
    let input = json!({"path": "a", "limit": "5", "recursive": "true", "items": "[1]"});
    assert!(validate(&spec(), &input).is_ok());
}

#[test]
fn irreparable_arguments_name_the_field_and_expected_type() {
    let cases = [
        (
            json!({"path": "a", "limit": "many"}),
            "field 'limit' must be integer",
        ),
        (
            json!({"path": "a", "recursive": "maybe"}),
            "field 'recursive' must be boolean",
        ),
        (
            json!({"path": "a", "items": "not a list"}),
            "field 'items' must be array",
        ),
        (
            json!({"path": "a", "options": [1]}),
            "field 'options' must be object",
        ),
        (json!({"path": ["a"]}), "field 'path' must be string"),
    ];
    for (input, expected) in cases {
        let message = validate(&spec(), &input).unwrap_err().message;
        assert!(message.contains(expected), "{message}");
        assert!(message.contains("but got"), "{message}");
    }
}

#[test]
fn missing_required_field_is_named() {
    let message = validate(&spec(), &json!({"limit": 1})).unwrap_err().message;
    assert!(message.contains("missing required field 'path'"));
}
