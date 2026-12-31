use serde_json::{Value, json};

use super::schema::{kind_map, required_fields};
use super::spec::{ArgKind, ToolSource, ToolSpec};
use crate::agent::{INVALID_MCP_CALL, MAX_MCP_ARGUMENT_BYTES};
use crate::approval::{Risk, consent_spec};
use crate::tools::{agent_tools, tool_name};

const MCP_CALL: &str = "mcp";
const MCP_ARGUMENTS: &str = "arguments";
const MCP_NAME_PREFIX: &str = "mcp";
const BROWSER_TOOLS: [&str; 22] = [
    "click",
    "dblclick",
    "click_xy",
    "hover",
    "drag",
    "type",
    "scroll",
    "press",
    "shortcut",
    "select",
    "check",
    "batch",
    "eval_js",
    "navigate",
    "open_tab",
    "close_tab",
    "switch_tab",
    "list_tabs",
    "screenshot",
    "wait_selector",
    "webmcp",
    "read_page",
];

pub fn builtin_specs() -> Vec<ToolSpec> {
    agent_tools().iter().map(spec_from_schema).collect()
}

fn spec_from_schema(tool: &Value) -> ToolSpec {
    let name = tool_name(tool);
    let parameters = &tool["function"]["parameters"];
    let spec = ToolSpec::new(name, source_of(name), base_risk(name));
    if name != MCP_CALL {
        return typed(spec, parameters);
    }
    let mut spec = spec.require(required_fields(parameters));
    for (field, kind) in kind_map(parameters) {
        if matches!(kind, ArgKind::Object | ArgKind::Array) {
            spec = spec.with_kind(&field, kind);
        }
    }
    harden_mcp_call(spec)
}

fn typed(spec: ToolSpec, parameters: &Value) -> ToolSpec {
    kind_map(parameters)
        .into_iter()
        .fold(spec, |spec, (field, kind)| spec.with_kind(&field, kind))
}

fn harden_mcp_call(spec: ToolSpec) -> ToolSpec {
    spec.rejecting_blank()
        .with_byte_limit(MCP_ARGUMENTS, MAX_MCP_ARGUMENT_BYTES)
        .with_rejection_message(INVALID_MCP_CALL)
}

fn source_of(name: &str) -> ToolSource {
    if BROWSER_TOOLS.contains(&name) {
        ToolSource::Browser
    } else if name.starts_with(MCP_NAME_PREFIX) {
        ToolSource::Mcp
    } else {
        ToolSource::Agent
    }
}

fn base_risk(name: &str) -> Risk {
    consent_spec(name, &json!({})).map_or(Risk::Read, |consent| consent.risk)
}
