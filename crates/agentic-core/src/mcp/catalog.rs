use serde_json::{Value, json};

pub const CATALOG_TOOL_LIMIT: usize = 60;
pub const CATALOG_BUDGET: usize = 24_000;
pub const DESCRIPTION_CHARS: usize = 240;
pub const SCHEMA_PROPERTY_LIMIT: usize = 32;
pub const OUTPUT_PREVIEW_CHARS: usize = 3000;
const ABBREVIATED_NOTE: &str = "Schema abbreviated to fit the context budget";

#[derive(Debug, Clone, PartialEq)]
pub struct McpTool {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

pub fn parse_tools(result: &Value) -> Vec<McpTool> {
    result["tools"]
        .as_array()
        .map(|tools| {
            tools
                .iter()
                .filter_map(|tool| {
                    Some(McpTool {
                        name: tool["name"].as_str()?.to_string(),
                        description: tool["description"].as_str().unwrap_or("").to_string(),
                        input_schema: tool["inputSchema"].clone(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn tool_catalog(tools: &[McpTool]) -> String {
    let mut entries = Vec::new();
    let mut remaining = CATALOG_BUDGET;
    for tool in tools.iter().take(CATALOG_TOOL_LIMIT) {
        let mut entry = json!({
            "name": tool.name,
            "description": tool.description.chars().take(DESCRIPTION_CHARS).collect::<String>(),
            "inputSchema": tool.input_schema,
        });
        if entry.to_string().len() > remaining / 2 {
            entry["inputSchema"] = abbreviated_schema(&tool.input_schema);
        }
        let bytes = entry.to_string().len();
        if bytes > remaining {
            break;
        }
        remaining -= bytes;
        entries.push(entry);
    }
    json!({"count": tools.len(), "tools": entries}).to_string()
}

fn abbreviated_schema(schema: &Value) -> Value {
    let properties = schema["properties"].as_object().map(|properties| {
        properties
            .keys()
            .take(SCHEMA_PROPERTY_LIMIT)
            .cloned()
            .collect::<Vec<_>>()
    });
    json!({"required": schema["required"], "properties": properties, "note": ABBREVIATED_NOTE})
}

pub fn preview(value: &Value) -> String {
    value
        .to_string()
        .chars()
        .take(OUTPUT_PREVIEW_CHARS)
        .collect()
}
