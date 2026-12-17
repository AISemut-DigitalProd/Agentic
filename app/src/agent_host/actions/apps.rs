use agentic_core::agent::ActionOutcome;
use agentic_core::files::{allowed_roots_from, resolve_in_roots};
use agentic_core::settings::home_dir;
use agentic_linux::apps::{
    application_dirs, focus_app, open_app as launch_app, open_path as show_path,
};
use serde_json::Value;

use crate::agent_host::PageExecutor;

pub fn desktop_focus(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let app = action["app"].as_str().unwrap_or_default();
    let report = focus_app(app, &application_dirs());
    executor.log(&format!("◉ {report}"));
    observe(report)
}

pub fn open_app(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let raw = action["name_or_path"].as_str().unwrap_or_default().trim();
    let out = launch_app(raw, &application_dirs());
    executor.log(&format!("🚀 open_app: {raw}"));
    observe(out)
}

pub fn open_path(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let raw = action["path"].as_str().unwrap_or_default();
    let out = match resolve_in_roots(&allowed_roots_from(&home_dir()), raw) {
        Ok(path) => show_path(&path),
        Err(error) => format!("Error: {error}"),
    };
    executor.log(&format!("📂 open_path: {raw}"));
    observe(out)
}

fn observe(observation: String) -> ActionOutcome {
    ActionOutcome::Continue { observation }
}
