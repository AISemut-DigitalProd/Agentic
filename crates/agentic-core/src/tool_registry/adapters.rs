use serde_json::Value;

use super::schema::{kind_map, required_fields};
use super::spec::{ToolSource, ToolSpec};
use crate::approval::Risk;
use crate::mcp::McpTool;

const MCP_LABEL_PREFIX: &str = "mcp";
const WEBMCP_LABEL_PREFIX: &str = "webmcp";

pub fn mcp_server_label(server: &str, tool: &str) -> String {
    format!("{MCP_LABEL_PREFIX}.{server}.{tool}")
}

pub fn mcp_server_specs(server: &str, tools: &[McpTool]) -> Vec<ToolSpec> {
    tools
        .iter()
        .map(|tool| {
            let label = mcp_server_label(server, &tool.name);
            schema_spec(&label, ToolSource::Mcp, &tool.input_schema)
        })
        .collect()
}

pub fn webmcp_spec(tool: &McpTool) -> ToolSpec {
    let label = format!("{WEBMCP_LABEL_PREFIX}.{}", tool.name);
    schema_spec(&label, ToolSource::Browser, &tool.input_schema)
}

fn schema_spec(label: &str, source: ToolSource, schema: &Value) -> ToolSpec {
    let mut spec = ToolSpec::new(label, source, Risk::External).require(required_fields(schema));
    for (field, kind) in kind_map(schema) {
        spec = spec.with_kind(&field, kind);
    }
    spec
}
