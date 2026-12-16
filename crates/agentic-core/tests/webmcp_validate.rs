use agentic_core::mcp::webmcp::validate_webmcp_args;
use serde_json::json;

#[test]
fn validates_types_and_required() {
    let schema = json!({
        "type": "object",
        "required": ["query"],
        "properties": {
            "query": {"type": "string"},
            "limit": {"type": "integer", "minimum": 1, "maximum": 20},
            "ratio": {"type": "number"},
            "exact": {"type": "boolean"},
            "nothing": {"type": "null"}
        },
        "additionalProperties": true
    });
    let valid = json!({"query": "x", "limit": 5, "ratio": 0.5, "exact": true, "nothing": null});
    assert!(validate_webmcp_args(&valid, &schema).is_ok());
    assert_eq!(
        validate_webmcp_args(&json!({"limit": 5}), &schema).unwrap_err(),
        "args.query: missing required property"
    );
    assert_eq!(
        validate_webmcp_args(&json!({"query": 1}), &schema).unwrap_err(),
        "args.query: expected string, got integer"
    );
    for invalid in [
        json!({"query": "x", "limit": 1.5}),
        json!({"query": "x", "limit": 21}),
        json!({"query": "x", "limit": 0}),
        json!({"query": "x", "exact": "yes"}),
        json!({"query": "x", "nothing": 0}),
        json!("not an object"),
    ] {
        assert!(
            validate_webmcp_args(&invalid, &schema).is_err(),
            "{invalid}"
        );
    }
}

#[test]
fn validates_enum_and_lengths() {
    let schema = json!({
        "type": "object",
        "properties": {
            "mode": {"type": "string", "enum": ["fast", "slow"]},
            "name": {"type": "string", "minLength": 3, "maxLength": 5}
        }
    });
    assert!(validate_webmcp_args(&json!({"mode": "fast", "name": "abcd"}), &schema).is_ok());
    assert_eq!(
        validate_webmcp_args(&json!({"mode": "medium"}), &schema).unwrap_err(),
        r#"args.mode: must be one of ["fast", "slow"]"#
    );
    assert!(validate_webmcp_args(&json!({"name": "ab"}), &schema).is_err());
    assert!(validate_webmcp_args(&json!({"name": "abcdef"}), &schema).is_err());
    assert!(validate_webmcp_args(&json!({"name": "ééé"}), &schema).is_ok());
}

#[test]
fn validates_nested_objects_and_items() {
    let schema = json!({
        "type": "object",
        "properties": {
            "user": {"type": "object", "required": ["id"], "properties": {"id": {"type": "integer"}}},
            "tags": {"type": "array", "items": {"type": "string", "minLength": 1}}
        }
    });
    let valid = json!({"user": {"id": 7}, "tags": ["a", "b"]});
    assert!(validate_webmcp_args(&valid, &schema).is_ok());
    let missing = validate_webmcp_args(&json!({"user": {}}), &schema).unwrap_err();
    assert!(missing.contains("args.user.id"), "{missing}");
    let nested = validate_webmcp_args(&json!({"user": {"id": "7"}}), &schema).unwrap_err();
    assert!(nested.contains("args.user.id"), "{nested}");
    let item = validate_webmcp_args(&json!({"tags": ["a", 2]}), &schema).unwrap_err();
    assert!(item.contains("args.tags[1]"), "{item}");
    let empty = validate_webmcp_args(&json!({"tags": [""]}), &schema).unwrap_err();
    assert_eq!(empty, "args.tags[0]: must be at least 1 characters");
}

#[test]
fn accepts_type_lists_and_unknown_schema() {
    let nullable = json!({"type": ["string", "null"]});
    assert!(validate_webmcp_args(&json!("x"), &nullable).is_ok());
    assert!(validate_webmcp_args(&json!(null), &nullable).is_ok());
    assert!(validate_webmcp_args(&json!(3), &nullable).is_err());
    assert!(validate_webmcp_args(&json!({"anything": 1}), &json!({})).is_ok());
    assert!(validate_webmcp_args(&json!({"anything": 1}), &json!(null)).is_ok());
}
