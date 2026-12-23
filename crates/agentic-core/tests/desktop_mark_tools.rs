use std::collections::HashSet;

use agentic_core::approval::{
    CREDENTIAL_REFUSAL, HostSource, Risk, consent_spec, refuse_credential_entry,
};
use agentic_core::tools::{
    agent_tools, find_tools, is_read_only, is_schema_tool, tool_call_to_action, tool_name,
    visible_tools,
};
use serde_json::{Value, json};

const MARK_TOOLS: [&str; 3] = [
    "desktop_snapshot",
    "desktop_click_mark",
    "desktop_type_mark",
];

fn schema_of(name: &str) -> Value {
    agent_tools()
        .into_iter()
        .find(|tool| tool_name(tool) == name)
        .unwrap_or_else(|| panic!("{name} is not in the tool schema"))
}

#[test]
fn every_mark_tool_is_a_schema_tool_with_the_documented_arguments() {
    for name in MARK_TOOLS {
        assert!(is_schema_tool(name), "{name}");
    }
    let click = schema_of("desktop_click_mark");
    assert_eq!(click["function"]["parameters"]["required"], json!(["mark"]));
    let typing = schema_of("desktop_type_mark");
    assert_eq!(
        typing["function"]["parameters"]["required"],
        json!(["mark", "text"])
    );
    assert_eq!(
        schema_of("desktop_snapshot")["function"]["parameters"]["required"],
        json!([])
    );
}

#[test]
fn mark_tools_are_deferred_and_found_by_tool_search() {
    let all = agent_tools();
    let visible = visible_tools(&all, &HashSet::new());
    for name in MARK_TOOLS {
        assert!(visible.iter().all(|tool| tool_name(tool) != name), "{name}");
    }
    let selected = find_tools(&all, "select:desktop_snapshot,desktop_click_mark");
    assert_eq!(selected.len(), 2);
    let searched: Vec<String> = find_tools(&all, "numbered desktop window marks")
        .iter()
        .map(|tool| tool_name(tool).to_string())
        .collect();
    assert!(searched.contains(&"desktop_snapshot".to_string()));
}

#[test]
fn clicking_and_typing_marks_need_desktop_consent_but_snapshots_do_not() {
    let click = consent_spec("desktop_click_mark", &json!({"mark": 3})).unwrap();
    assert_eq!(
        (click.risk, click.tool.as_str()),
        (Risk::External, "desktop.mouse")
    );
    let typing = consent_spec("desktop_type_mark", &json!({"mark": 3, "text": "a"})).unwrap();
    assert_eq!(typing.tool, "desktop.keyboard");
    assert_eq!(typing.host, HostSource::Fixed("system"));
    assert!(is_read_only("desktop_snapshot"));
    assert_eq!(consent_spec("desktop_snapshot", &json!({})), None);
}

#[test]
fn typing_a_password_into_a_mark_is_refused() {
    let action = json!({"mark": 2, "text": "my password is hunter2"});
    assert_eq!(
        refuse_credential_entry("desktop_type_mark", &action),
        Some(CREDENTIAL_REFUSAL)
    );
}

#[test]
fn transcribe_tab_needs_consent_and_is_discoverable() {
    let spec = consent_spec("transcribe_tab", &json!({})).unwrap();
    assert_eq!(
        (spec.risk, spec.tool.as_str()),
        (Risk::Write, "agent.transcribe")
    );
    let all = agent_tools();
    let found = find_tools(&all, "transcribe audio");
    assert!(found.iter().any(|tool| tool_name(tool) == "transcribe_tab"));
}

#[test]
fn mark_tool_calls_keep_their_arguments_as_actions() {
    let action = tool_call_to_action("desktop_click_mark", &json!({"mark": 4, "snapshot": 2}));
    assert_eq!(action["action"], "desktop_click_mark");
    assert_eq!(action["mark"], 4);
    assert_eq!(action["snapshot"], 2);
}
