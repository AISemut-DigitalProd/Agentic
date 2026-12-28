use std::sync::mpsc::Sender;

use agentic_core::agent::{ActionExecutor, ActionOutcome, CompletionEvent, PageView};
use serde_json::Value;
use tauri::AppHandle;

use super::actions::{nth_tab_host, prefetch_research, route};
use super::narration::Narration;
use super::panel_ui::emit_log;
use crate::tabs::{agent_webview, tab_id_of};

pub struct PageExecutor {
    pub(super) app: AppHandle,
    pub(super) completions: Sender<CompletionEvent>,
    pub(super) pointer_mode: String,
    pub(super) has_vision: bool,
    narration: Option<Narration>,
}

impl PageExecutor {
    pub fn new(app: AppHandle, completions: Sender<CompletionEvent>, pointer_mode: String) -> Self {
        Self {
            app,
            completions,
            pointer_mode,
            has_vision: false,
            narration: None,
        }
    }

    pub fn with_narration(mut self, narration: Narration) -> Self {
        self.narration = Some(narration);
        self
    }

    pub fn with_vision(mut self, has_vision: bool) -> Self {
        self.has_vision = has_vision;
        self
    }

    pub(super) fn log(&self, line: &str) {
        emit_log(&self.app, line);
    }
}

impl ActionExecutor for PageExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        if let Some(narration) = &self.narration {
            narration.announce(action);
        }
        route(self, action)
    }

    fn page_view(&self) -> Option<PageView> {
        let webview = agent_webview(&self.app)?;
        let url = webview.url().ok()?;
        let host = match url.scheme() {
            "http" | "https" => url.host_str().unwrap_or_default().to_string(),
            _ => String::new(),
        };
        Some(PageView {
            tab_id: tab_id_of(webview.label())?,
            url: url.to_string(),
            host,
        })
    }

    fn tab_host(&self, index: usize) -> Option<String> {
        nth_tab_host(self, index)
    }

    fn prefetch(&self, actions: &[Value]) {
        prefetch_research(&self.app, actions);
    }
}
