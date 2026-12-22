use std::collections::HashSet;

use agentic_core::tools::{
    EXTENSION_TOOL_COUNT, PRODUCT_NAME, TOOL_COUNT, agent_tools, is_read_only, is_schema_tool,
    openai_tools, tool_call_to_action,
};
use serde_json::{Value, json};

const GOLDEN: &str = include_str!("fixtures/mochi_openai_tools.json");
const VALID_TYPES: [&str; 6] = ["string", "number", "integer", "boolean", "array", "object"];
const ALTERNATIVE_KEYS: [&str; 3] = ["enum", "oneOf", "anyOf"];

#[test]
fn exactly_ninety_one_tools_match_mochi_verbatim() {
    let golden: Vec<Value> = serde_json::from_str(GOLDEN).unwrap();
    let tools = openai_tools();
    assert_eq!(tools.len(), TOOL_COUNT);
    assert_eq!(tools, golden);
}

#[test]
fn tool_names_are_unique_and_never_mention_slancar() {
    let mut names = HashSet::new();
    for tool in openai_tools() {
        let name = tool["function"]["name"].as_str().unwrap().to_string();
        assert!(names.insert(name.clone()), "duplicate tool: {name}");
        assert!(
            !tool.to_string().contains("Slancar"),
            "{name} still says Slancar"
        );
    }
    let branded = openai_tools()
        .iter()
        .filter(|tool| tool.to_string().contains(PRODUCT_NAME))
        .count();
    assert!(branded > 0);
}

#[test]
fn every_tool_schema_is_model_ready() {
    for tool in openai_tools() {
        assert_eq!(tool["type"], "function");
        let function = &tool["function"];
        let name = function["name"].as_str().expect("tool name");
        assert!(!name.trim().is_empty(), "empty tool name");
        let description = function["description"].as_str().unwrap_or_default();
        assert!(!description.trim().is_empty(), "{name}: empty description");
        let parameters = &function["parameters"];
        assert_eq!(
            parameters["type"], "object",
            "{name}: parameters must be object"
        );
        let properties = parameters["properties"]
            .as_object()
            .unwrap_or_else(|| panic!("{name}: properties must be an object"));
        let required = parameters["required"]
            .as_array()
            .unwrap_or_else(|| panic!("{name}: required must be an array"));
        for entry in required {
            let entry = entry.as_str().expect("required entry");
            assert!(
                properties.contains_key(entry),
                "{name}: required '{entry}' missing"
            );
        }
        for (property, schema) in properties {
            let schema = schema
                .as_object()
                .unwrap_or_else(|| panic!("{name}.{property}: schema must be an object"));
            let has_alternative = ALTERNATIVE_KEYS.iter().any(|key| schema.contains_key(*key));
            match schema.get("type").and_then(Value::as_str) {
                Some(kind) => assert!(VALID_TYPES.contains(&kind), "{name}.{property}: {kind}"),
                None => assert!(has_alternative, "{name}.{property}: needs a type or enum"),
            }
        }
    }
}

#[test]
fn every_tool_maps_to_a_legacy_action() {
    for tool in openai_tools() {
        let name = tool["function"]["name"].as_str().unwrap();
        let action = tool_call_to_action(name, &json!({}));
        assert!(action.is_object(), "{name}: mapping must produce an object");
        assert!(
            !action["action"].as_str().unwrap_or_default().is_empty(),
            "{name}"
        );
    }
}

#[test]
fn openui_and_opencli_keep_their_arguments() {
    let openui = tool_call_to_action(
        "render_openui",
        &json!({"title": "Report", "components": [{"type": "hero"}]}),
    );
    assert_eq!(openui["action"], "render_openui");
    assert_eq!(openui["title"], "Report");
    assert!(openui["components"].is_array());
    let cli = tool_call_to_action(
        "opencli",
        &json!({"args": ["hn", "top", "--limit", "10"], "timeout_secs": 10}),
    );
    assert_eq!(cli["action"], "opencli");
    assert_eq!(cli["args"][0], "hn");
    assert_eq!(cli["timeout_secs"], 10);
    assert!(is_read_only("render_openui"));
    assert!(!is_read_only("opencli"));
}

#[test]
fn agent_tools_append_describe_image_after_the_mochi_set() {
    let tools = agent_tools();
    assert_eq!(tools.len(), TOOL_COUNT + EXTENSION_TOOL_COUNT);
    assert_eq!(tools[..TOOL_COUNT], openai_tools()[..]);
    let extra = &tools[TOOL_COUNT]["function"];
    assert_eq!(extra["name"], "describe_image");
    assert_eq!(extra["parameters"]["required"], json!(["path"]));
    assert!(is_schema_tool("describe_image"));
    assert!(is_read_only("describe_image"));
    let action = tool_call_to_action("describe_image", &json!({"path": "Pictures/a.png"}));
    assert_eq!(
        action,
        json!({"action": "describe_image", "path": "Pictures/a.png"})
    );
}

#[test]
fn ask_cli_agent_lists_every_cli_agent() {
    let tool = agent_tools()
        .into_iter()
        .find(|tool| tool["function"]["name"] == "ask_cli_agent")
        .unwrap();
    let ids: Vec<&str> = tool["function"]["parameters"]["properties"]["agent"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(ids.len(), agentic_core::cli_agents::CLI_AGENTS.len());
    assert!(!is_read_only("ask_cli_agent"));
}
