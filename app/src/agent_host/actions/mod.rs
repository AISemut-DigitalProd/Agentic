mod ai_tab;
mod apps;
mod assert;
mod completion;
mod desktop;
mod desktop_marks;
mod export;
mod image;
mod inspect;
mod navigation;
mod page;
mod page_guard_actions;
mod screen;
mod skills;
mod tabs;
mod upload_prompt;
mod visual;
mod visual_ocr;
mod wait;
mod web;
mod web_prefetch;
mod webmcp;

use std::time::Duration;

use agentic_core::agent::ActionOutcome;
use agentic_core::tools::{ACTION_KEY, describe_action};
use serde_json::Value;
use tauri::Webview;

pub use navigation::NAVIGATE_SETTLE;
pub use tabs::nth_tab_host;
pub use wait::{action_wait, is_failed_snippet};
pub use web_prefetch::prefetch_research;

use super::PageExecutor;
use crate::bridge::JS_ACTIONS;
use crate::tabs::agent_webview;

pub(super) const WAIT_SELECTOR: &str = "wait_selector";
const UNKNOWN_WAIT: Duration = Duration::from_millis(600);
const NAMELESS_ACTION_OBSERVATION: &str =
    "The last tool call had no tool name. Call one of the available tools by its exact name.";

pub fn route(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let name = action[ACTION_KEY].as_str().unwrap_or_default();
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
        "inspect_visual" => visual::inspect_visual(executor, action),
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
        "open_app" => apps::open_app(executor, action),
        "open_path" => apps::open_path(executor, action),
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

fn active_page(executor: &PageExecutor) -> Option<Webview> {
    agent_webview(&executor.app)
}
