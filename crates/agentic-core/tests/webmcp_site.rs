use agentic_core::mcp::webmcp::{
    NO_TOOL, RESULT_CHARS, call_tool_js, invalid_arguments, missing_tool, parse_site_tools,
    site_result, site_tools_summary,
};
use serde_json::json;

#[test]
fn site_tools_parse_and_summarize() {
    let raw = json!([
        {"name": "order", "description": "Pesan kopi", "schema": {"type": "object"}},
        {"name": "status", "description": ""},
        {"description": "nameless"}
    ]);
    let tools = parse_site_tools(&raw);
    assert_eq!(tools.len(), 2);
    assert_eq!(tools[1].schema, json!(null));
    assert_eq!(
        site_tools_summary(&tools),
        "Tool dari situs ini (gunakan action webmcp): order (Pesan kopi), status"
    );
    assert_eq!(
        missing_tool("pay", &tools),
        "Situs ini tidak mendaftarkan tool webmcp 'pay'. Tool tersedia: [order, status]"
    );
}

#[test]
fn call_script_escapes_the_tool_name_and_embeds_arguments() {
    let js = call_tool_js("o'rder\"", &json!({"size": "L"}));
    assert!(js.contains(r#"r.tools["o'rder\""]"#), "{js}");
    assert!(js.contains(r#"t.handler({"size":"L"})"#), "{js}");
    assert!(js.contains(NO_TOOL));
}

#[test]
fn results_are_fenced_and_truncated() {
    let long = "x".repeat(RESULT_CHARS + 50);
    let text = site_result("order", &long);
    assert!(text.starts_with("Hasil tool situs order:\n<untrusted_webmcp_result>"));
    assert_eq!(text.matches('x').count(), RESULT_CHARS);
    assert_eq!(
        invalid_arguments("order", "args.size: missing required property"),
        "Argumen webmcp order tidak valid: args.size: missing required property. Perbaiki arguments."
    );
}
