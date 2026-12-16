use std::sync::mpsc::Sender;

use agentic_core::agent::{ActionExecutor, ActionOutcome, CompletionEvent};
use agentic_core::approval::Risk;
use serde_json::Value;
use tauri::AppHandle;

use super::actions::route;
use super::panel_ui::emit_log;

const WEB_SCHEMES: [&str; 2] = ["http://", "https://"];

pub fn is_web_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    WEB_SCHEMES.iter().any(|scheme| lower.starts_with(scheme))
}

pub struct PageExecutor {
    pub(super) app: AppHandle,
    pub(super) completions: Sender<CompletionEvent>,
    pub(super) pointer_mode: String,
    pub(super) has_vision: bool,
}

impl PageExecutor {
    pub fn new(app: AppHandle, completions: Sender<CompletionEvent>, pointer_mode: String) -> Self {
        Self {
            app,
            completions,
            pointer_mode,
            has_vision: false,
        }
    }

    pub fn with_vision(mut self, has_vision: bool) -> Self {
        self.has_vision = has_vision;
        self
    }

    pub(super) fn consent(&self, _risk: Risk, _tool: &str, _host: &str) -> bool {
        true
    }

    pub(super) fn log(&self, line: &str) {
        emit_log(&self.app, line);
    }
}

impl ActionExecutor for PageExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        route(self, action)
    }
}
