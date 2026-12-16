use std::time::Duration;

use agentic_core::agent::{ActionExecutor, ActionOutcome};
use serde_json::Value;
use tauri::{AppHandle, Url};

use super::panel_ui::emit_log;
use crate::tabs::{active_webview, open_tab};

pub const NAVIGATE_SETTLE: Duration = Duration::from_millis(2500);
const NAVIGATE_WITHOUT_URL: &str = "navigate action without url.";
const URL_REJECTED: &str = "URL rejected (http/https only).";
const DEFAULT_SUMMARY: &str = "selesai";
const WEB_SCHEMES: [&str; 2] = ["http://", "https://"];

pub fn is_web_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    WEB_SCHEMES.iter().any(|scheme| lower.starts_with(scheme))
}

pub struct PageExecutor {
    app: AppHandle,
}

impl PageExecutor {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }

    fn navigate(&self, url: Option<&str>) -> ActionOutcome {
        let Some(url) = url else {
            return self.reject(NAVIGATE_WITHOUT_URL);
        };
        if !is_web_url(url) {
            return self.reject(URL_REJECTED);
        }
        emit_log(&self.app, &format!("→ navigate {url}"));
        if let Err(error) = open_or_navigate(&self.app, url) {
            return ActionOutcome::Continue {
                observation: format!("navigate failed: {error}"),
            };
        }
        ActionOutcome::Wait {
            observation: format!("navigated to {url}"),
            delay: NAVIGATE_SETTLE,
        }
    }

    fn reject(&self, reason: &str) -> ActionOutcome {
        emit_log(&self.app, reason);
        ActionOutcome::Continue {
            observation: reason.to_string(),
        }
    }
}

impl ActionExecutor for PageExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        match action["action"].as_str().unwrap_or_default() {
            "navigate" => self.navigate(action["url"].as_str()),
            "done" => ActionOutcome::Done {
                summary: action["summary"]
                    .as_str()
                    .unwrap_or(DEFAULT_SUMMARY)
                    .to_string(),
            },
            name => ActionOutcome::Continue {
                observation: format!("Unsupported action: {name}"),
            },
        }
    }
}

fn open_or_navigate(app: &AppHandle, url: &str) -> tauri::Result<()> {
    let Some(webview) = active_webview(app) else {
        return open_tab(app, url).map(|_| ());
    };
    let parsed = Url::parse(url.trim()).map_err(tauri::Error::InvalidUrl)?;
    webview.navigate(parsed)
}
