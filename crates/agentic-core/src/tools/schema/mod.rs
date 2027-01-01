mod audio;
mod builder;
mod cli_agents;
mod code;
mod desktop;
mod documents;
mod extensions;
mod files;
mod goals;
mod hermes_parity;
mod integrations;
mod marks;
mod mcp;
mod memory;
mod multi_agent;
mod navigation;
mod obsidian;
mod orchestration;
mod page;
mod planning;
mod render;
mod rollback;
mod run_control;
mod script;
mod skills;
mod slancar_parity;
mod swe;
mod tool_search;
mod visual;
mod watch;
mod web;

use std::collections::HashSet;
use std::sync::OnceLock;

use serde_json::Value;

pub use tool_search::{
    CORE_TOOLS, MAX_SEARCH_MATCHES, SELECT_PREFIX, TOOL_SEARCH, find_tools, is_core_tool,
    tool_name, visible_tools,
};

pub const TOOL_COUNT: usize = 91;
pub const EXTENSION_TOOL_COUNT: usize = 38;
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

pub fn agent_tools() -> Vec<Value> {
    [
        openai_tools(),
        extensions::extension_tools(),
        audio::audio_tools(),
        watch::watch_tools(),
        goals::goal_tools(),
        documents::documents_tools(),
        script::script_tools(),
        rollback::rollback_tools(),
        cli_agents::cli_agent_tools(),
        desktop::desktop_mark_tools(),
        slancar_parity::parity_tools(),
        obsidian::obsidian_tools(),
        multi_agent::multi_agent_tools(),
        swe::swe_tools(),
        hermes_parity::hermes_parity_tools(),
    ]
    .concat()
}

pub fn is_schema_tool(name: &str) -> bool {
    static NAMES: OnceLock<HashSet<String>> = OnceLock::new();
    NAMES
        .get_or_init(|| {
            agent_tools()
                .iter()
                .filter_map(|tool| tool["function"]["name"].as_str().map(str::to_string))
                .collect()
        })
        .contains(name)
}
