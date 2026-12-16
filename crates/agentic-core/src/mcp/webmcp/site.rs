use serde_json::{Value, json};

use crate::safety::fence_untrusted_content;

pub const SITE_REGISTRY: &str = "window.__agenticWebMCP";
pub const NO_TOOL: &str = "NO_TOOL";
pub const RESULT_CHARS: usize = 2000;
pub const SITE_TOOLS_GUIDE: &str = "Tool dari situs ini (gunakan action webmcp): ";

#[derive(Debug, Clone, PartialEq)]
pub struct SiteTool {
    pub name: String,
    pub description: String,
    pub schema: Value,
}

pub fn list_tools_js() -> String {
    format!(
        "(function(){{var r={SITE_REGISTRY};if(!r)return [];return Object.keys(r.tools).map(function(n){{var t=r.tools[n];return {{name:n,description:t.description||'',schema:t.schema||null}};}});}})()"
    )
}

pub fn call_tool_js(tool: &str, arguments: &Value) -> String {
    format!(
        "(async function(){{var r={SITE_REGISTRY};var t=r&&r.tools[{name}];if(!t)return '{NO_TOOL}';try{{var out=await t.handler({arguments});return JSON.stringify(out===undefined?null:out);}}catch(e){{return 'ERR '+e;}}}})()",
        name = json!(tool),
    )
}

pub fn parse_site_tools(value: &Value) -> Vec<SiteTool> {
    value
        .as_array()
        .map(|tools| {
            tools
                .iter()
                .filter_map(|tool| {
                    Some(SiteTool {
                        name: tool["name"].as_str()?.to_string(),
                        description: tool["description"].as_str().unwrap_or("").to_string(),
                        schema: tool.get("schema").cloned().unwrap_or(Value::Null),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn site_tools_summary(tools: &[SiteTool]) -> String {
    let names: Vec<String> = tools
        .iter()
        .map(|tool| match tool.description.is_empty() {
            true => tool.name.clone(),
            false => format!("{} ({})", tool.name, tool.description),
        })
        .collect();
    format!("{SITE_TOOLS_GUIDE}{}", names.join(", "))
}

pub fn invalid_arguments(tool: &str, error: &str) -> String {
    format!("Argumen webmcp {tool} tidak valid: {error}. Perbaiki arguments.")
}

pub fn missing_tool(tool: &str, available: &[SiteTool]) -> String {
    let names: Vec<&str> = available.iter().map(|tool| tool.name.as_str()).collect();
    format!(
        "Situs ini tidak mendaftarkan tool webmcp '{tool}'. Tool tersedia: [{}]",
        names.join(", ")
    )
}

pub fn site_result(tool: &str, raw: &str) -> String {
    let text: String = raw.chars().take(RESULT_CHARS).collect();
    format!(
        "Hasil tool situs {tool}:\n{}",
        fence_untrusted_content("webmcp_result", &text)
    )
}
