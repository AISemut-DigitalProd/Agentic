mod ai_tab;
mod apps;
mod assert;
mod completion;
mod desktop;
mod desktop_marks;
mod editor;
mod export;
mod hermes_tools;
mod image;
mod inspect;
mod navigation;
mod obsidian;
pub mod orchestrate;
mod page;
mod page_guard_actions;
mod screen;
mod skills;
mod swe;
mod tabs;
mod terminal;
mod upload_prompt;
mod visual;
mod visual_ocr;
mod wait;
mod web;
mod web_prefetch;
mod webmcp;

use std::time::{Duration, Instant};

use agentic_core::agent::{ActionOutcome, Observation};
use agentic_core::settings::load_settings;
use agentic_core::tools::{ACTION_KEY, describe_action};
use serde_json::Value;
use tauri::{Manager, Webview};

pub use navigation::NAVIGATE_SETTLE;
pub use tabs::nth_tab_host;
pub use wait::{action_wait, is_failed_snippet};
pub use web_prefetch::prefetch_research;

use super::PageExecutor;
use crate::bridge::{JS_ACTIONS, action_js};
use crate::browser_backends::{BrowserBackend, is_external_browser_action, run_external_action};
use crate::state::AppState;
use crate::tabs::agent_webview;

pub(super) const WAIT_SELECTOR: &str = "wait_selector";
const UNKNOWN_WAIT: Duration = Duration::from_millis(600);
const NAMELESS_ACTION_OBSERVATION: &str =
    "The last tool call had no tool name. Call one of the available tools by its exact name.";

pub fn route(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let name = action[ACTION_KEY].as_str().unwrap_or_default();
    if let Some(outcome) = try_external_browser(executor, name, action) {
        return outcome;
    }
    if JS_ACTIONS.contains(&name) || name == WAIT_SELECTOR {
        return page::run_js_action(executor, name, action);
    }
    match name {
        "navigate" => navigation::navigate(executor, action["url"].as_str()),
        "back" => navigation::back(executor, action),
        "open_tab" => tabs::open_new_tab(executor, action),
        "switch_tab" => tabs::switch_to_tab(executor, action),
        "close_tab" => tabs::close_nth_tab(executor, action),
        "list_tabs" => tabs::list_open_tabs(executor),
        "screenshot" => visual::screenshot(executor),
        "inspect_visual" | "vision_analyze" => visual::inspect_visual(executor, action),
        "terminal" => terminal::run_terminal(executor, action),
        "process_manage" => terminal::manage_process(executor, action),
        "describe_image" => image::describe_image(executor, action),
        "inspect_page" => inspect::inspect_page(executor),
        "upload_file" => page_guard_actions::upload_file(executor, action),
        "handle_dialog" => page_guard_actions::handle_dialog(executor, action),
        "browser_diagnostics" => inspect::browser_diagnostics(executor),
        "assert" => assert::assert_text(executor, action),
        "install_skill" => skills::install_skill(executor, action),
        "webmcp" => webmcp::call_site_tool(executor, action),
        "desktop_move" => desktop::desktop_move(executor, action),
        "desktop_click" => desktop::desktop_click(executor, action),
        "desktop_type" => desktop::desktop_type(executor, action),
        "desktop_key" => desktop::desktop_key(executor, action),
        "desktop_scroll" => desktop::desktop_scroll(executor, action),
        "desktop_snapshot" => desktop_marks::desktop_snapshot(executor),
        "desktop_click_mark" => desktop_marks::desktop_click_mark(executor, action),
        "desktop_type_mark" => desktop_marks::desktop_type_mark(executor, action),
        "export_pdf" => export::export_pdf(executor, action),
        "export_image" => export::export_image(executor, action),
        "screen_text" => screen::screen_text(executor),
        "desktop_focus" => apps::desktop_focus(executor, action),
        "applescript" => hermes_tools::run_applescript(executor, action),
        "computer_use" => hermes_tools::computer_use(executor, action),
        "memory_fts_search" => hermes_tools::memory_fts_search(executor, action),
        "bot_message" => hermes_tools::bot_message_tool(executor, action),
        "open_app" => apps::open_app(executor, action),
        "open_path" => apps::open_path(executor, action),
        "editor_open" => editor::editor_open(executor, action),
        "editor_context" => editor::editor_context(executor, action),
        "editor_patch" => editor::editor_patch(executor, action),
        "repo_map" => swe::repo_map_tool(executor, action),
        "apply_multi_patch" => swe::multi_patch_tool(executor, action),
        "swe_autonomous_run" => swe::autonomous_run_tool(executor, action),
        "obsidian_search" => obsidian::obsidian_search(executor, action),
        "obsidian_read_note" => obsidian::obsidian_read_note(executor, action),
        "obsidian_remember" => obsidian::obsidian_remember(executor, action),
        "obsidian_sync" => obsidian::obsidian_sync(executor, action),
        "parallel_subagents" => orchestrate::parallel_subagents(executor, action),
        "run_workflow" => orchestrate::run_workflow_tool(executor, action),
        "swarm" => orchestrate::swarm_tool(executor, action),
        "web_search" => web::web_search(executor, action),
        "web_extract" | "background_browse" => web::web_extract(executor, action),
        "read_ai_tab" => ai_tab::read_ai_tab(executor),
        other => unknown(executor, other),
    }
}

fn unknown(executor: &PageExecutor, name: &str) -> ActionOutcome {
    if name.trim().is_empty() {
        return ActionOutcome::Wait {
            observation: NAMELESS_ACTION_OBSERVATION.into(),
            delay: UNKNOWN_WAIT,
        };
    }
    let message = format!("Unknown action: {name}");
    executor.log(&message);
    ActionOutcome::Wait {
        observation: message,
        delay: UNKNOWN_WAIT,
    }
}

fn ok_summary(action: &Value) -> String {
    let name = action[ACTION_KEY].as_str().unwrap_or_default();
    format!("ok: {name} {}", describe_action(action))
}

fn try_external_browser(executor: &PageExecutor, name: &str, action: &Value) -> Option<ActionOutcome> {
    if !is_external_browser_action(name) {
        return None;
    }
    let settings = load_settings(&executor.app.state::<AppState>().paths);
    let backend = BrowserBackend::parse(&settings.browser_backend);
    if backend == BrowserBackend::Integrated {
        return None;
    }
    let js_code = JS_ACTIONS.contains(&name).then(|| action_js(action, &executor.pointer_mode));
    let app = executor.app.clone();
    let cdp_url = settings.chrome_cdp_url;
    let name_owned = name.to_string();
    let action_owned = action.clone();
    executor.log(&format!("→ [{}] {name}", backend.id()));
    completion::send_when_ready(executor.completions.clone(), async move {
        let text = run_external_action(app, backend, cdp_url, name_owned, action_owned, js_code).await;
        Observation::new(text, Instant::now())
    });
    Some(ActionOutcome::Async)
}

fn active_page(executor: &PageExecutor) -> Option<Webview> {
    agent_webview(&executor.app)
}
