mod builder;
mod code;
mod desktop;
mod files;
mod integrations;
mod mcp;
mod memory;
mod navigation;
mod orchestration;
mod page;
mod planning;
mod render;
mod run_control;
mod skills;
mod visual;
mod web;

use serde_json::Value;

pub const TOOL_COUNT: usize = 91;
pub const PRODUCT_NAME: &str = "AISemut_Agentic";

pub fn openai_tools() -> Vec<Value> {
    [
        planning::plan_tools(),
        page::interaction_tools(),
        visual::capture_tools(),
        page::script_tools(),
        navigation::bookmark_tools(),
        navigation::navigation_tools(),
        render::render_tools(),
        integrations::integration_tools(),
        render::export_tools(),
        desktop::desktop_tools(),
        memory::memory_tools(),
        web::web_tools(),
        files::file_tools(),
        files::file_desktop_tools(),
        code::code_tools(),
        orchestration::orchestration_tools(),
        page::page_guard_tools(),
        visual::recall_tools(),
        skills::skill_tools(),
        mcp::mcp_tools(),
        run_control::run_control_tools(),
    ]
    .concat()
}
