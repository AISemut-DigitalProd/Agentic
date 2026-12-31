use serde_json::Value;

use super::schema::{agent_tools, tool_name};

pub const BROWSER_HOST_TOOLS: [&str; 44] = [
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
    "back",
    "switch_tab",
    "close_tab",
    "list_tabs",
    "screenshot",
    "inspect_visual",
    "describe_image",
    "inspect_page",
    "upload_file",
    "handle_dialog",
    "browser_diagnostics",
    "assert",
    "install_skill",
    "webmcp",
    "desktop_move",
    "desktop_click",
    "desktop_type",
    "desktop_key",
    "desktop_scroll",
    "desktop_snapshot",
    "desktop_click_mark",
    "desktop_type_mark",
    "export_pdf",
    "export_image",
    "screen_text",
    "desktop_focus",
    "open_app",
    "open_path",
    "read_ai_tab",
    "navigate",
    "open_tab",
];

pub fn is_browser_host_tool(name: &str) -> bool {
    BROWSER_HOST_TOOLS.contains(&name)
}

pub fn headless_tools() -> Vec<Value> {
    agent_tools()
        .into_iter()
        .filter(|tool| !is_browser_host_tool(tool_name(tool)))
        .collect()
}
