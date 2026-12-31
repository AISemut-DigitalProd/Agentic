use agentic_core::agent::INVALID_MCP_CALL;
use agentic_core::approval::{Approvals, Risk};
use agentic_core::mcp::McpTool;
use agentic_core::settings::AppPaths;
use agentic_core::tool_registry::{Admission, ToolRegistry, ToolSource};
use agentic_core::tools::{TOOL_COUNT, agent_tools};
use serde_json::{Value, json};
use tempfile::tempdir;

const SERVER: &str = "files";
const REMOTE_TOOL: &str = "read_file";
const REMOTE_LABEL: &str = "mcp.files.read_file";
const WEBMCP_LABEL: &str = "webmcp.lookup";
const OVERSIZED_BYTES: usize = 20_000;
const AUDIT_TAIL: usize = 10;

fn remote_tool(name: &str, schema: Value) -> McpTool {
    McpTool {
        name: name.into(),
        description: String::new(),
        input_schema: schema,
    }
}

fn file_schema() -> Value {
    json!({
        "type": "object",
        "properties": {"path": {"type": "string"}, "limit": {"type": "integer"}},
        "required": ["path"]
    })
}

fn rejection_message(admission: Admission) -> String {
    match admission {
        Admission::Rejected(rejection) => rejection.message,
        other => panic!("expected rejection, got {other:?}"),
    }
}

#[test]
fn every_agent_tool_is_registered() {
    let registry = ToolRegistry::builtin();
    assert!(registry.len() >= TOOL_COUNT);
    for tool in agent_tools() {
        let name = tool["function"]["name"].as_str().unwrap();
        assert!(registry.get(name).is_some(), "{name} missing");
    }
}

#[test]
fn sources_are_split_between_agent_mcp_and_browser() {
    let registry = ToolRegistry::builtin();
    assert_eq!(registry.get("click").unwrap().source, ToolSource::Browser);
    assert_eq!(registry.get("mcp").unwrap().source, ToolSource::Mcp);
    assert!(!registry.names_from(ToolSource::Agent).is_empty());
    assert!(
        registry
            .names_from(ToolSource::Browser)
            .contains(&"navigate")
    );
    assert_eq!(ToolSource::Mcp.label(), "mcp");
}

#[test]
fn unknown_tools_pass_through_unregistered() {
    let admission = ToolRegistry::builtin().admit("extension_tool", &json!({}));
    assert_eq!(admission, Admission::Unregistered);
}

#[test]
fn mcp_call_validation_keeps_the_legacy_message() {
    let registry = ToolRegistry::builtin();
    let cases = [
        json!({"server": "", "tool": "x"}),
        json!({"server": "files"}),
        json!({"server": "files", "tool": "  "}),
        json!({"server": "files", "tool": "x", "arguments": "text"}),
        json!({"server": "files", "tool": "x", "arguments": {"blob": "a".repeat(OVERSIZED_BYTES)}}),
    ];
    for case in cases {
        assert_eq!(
            rejection_message(registry.admit("mcp", &case)),
            INVALID_MCP_CALL
        );
    }
}

#[test]
fn valid_mcp_call_is_ready_with_external_risk() {
    let action = json!({"server": "files", "tool": "x", "arguments": {"a": 1}});
    match ToolRegistry::builtin().admit("mcp", &action) {
        Admission::Ready { risk, consent } => {
            assert_eq!(risk, Risk::External);
            assert!(consent.is_some());
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn read_only_tools_carry_read_risk_without_consent() {
    let admission = ToolRegistry::builtin().admit("list_tabs", &json!({}));
    assert_eq!(
        admission,
        Admission::Ready {
            risk: Risk::Read,
            consent: None
        }
    );
}

#[test]
fn page_actions_get_their_risk_from_the_shared_policy() {
    let admission = ToolRegistry::builtin().admit("eval_js", &json!({"script": "1"}));
    match admission {
        Admission::Ready { risk, .. } => assert_eq!(risk, Risk::External),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn builtin_tools_other_than_mcp_keep_their_lenient_runtime_contract() {
    let registry = ToolRegistry::builtin();
    let admission = registry.admit("milestone_update", &json!({"title": "x", "status": "done"}));
    assert!(matches!(admission, Admission::Ready { .. }));
}

#[test]
fn mcp_server_tools_are_adapted_with_schema_validation() {
    let mut registry = ToolRegistry::default();
    registry.register_mcp_tools(SERVER, &[remote_tool(REMOTE_TOOL, file_schema())]);
    let spec = registry.get(REMOTE_LABEL).unwrap();
    assert_eq!(spec.source, ToolSource::Mcp);
    assert_eq!(spec.base_risk, Risk::External);
    assert!(registry.admit(REMOTE_LABEL, &json!({"path": "a"})) != Admission::Unregistered);
    let missing = rejection_message(registry.admit(REMOTE_LABEL, &json!({})));
    assert!(missing.contains("path"));
    let wrong = rejection_message(registry.admit(REMOTE_LABEL, &json!({"path": ["a"]})));
    assert!(wrong.contains("must be string"));
}

#[test]
fn webmcp_tools_are_adapted_as_browser_tools() {
    let mut registry = ToolRegistry::default();
    registry.register_webmcp_tool(&remote_tool("lookup", file_schema()));
    assert_eq!(
        registry.get(WEBMCP_LABEL).unwrap().source,
        ToolSource::Browser
    );
}

#[test]
fn rejections_are_recorded_in_the_audit_log() {
    let dir = tempdir().unwrap();
    let paths = AppPaths::at(dir.path());
    let approvals = Approvals::from_paths(&paths, false);
    let registry = ToolRegistry::builtin();
    let Admission::Rejected(rejection) = registry.admit("mcp", &json!({})) else {
        panic!("expected rejection");
    };
    registry.audit_rejection(&approvals, &rejection);
    let entries = approvals.audit.tail(AUDIT_TAIL);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["tool"], "mcp");
    assert_eq!(entries[0]["ok"], false);
    assert_eq!(entries[0]["approved"], false);
}
