use std::time::Duration;

use agentic_core::agent::ActionOutcome;
use tauri::{AppHandle, Url};

use crate::agent_host::{PageExecutor, is_web_url};
use crate::tabs::{active_webview, open_tab};

pub const NAVIGATE_SETTLE: Duration = Duration::from_millis(2500);
const NAVIGATE_WITHOUT_URL: &str = "navigate action without url.";
const URL_REJECTED: &str = "URL rejected (http/https only).";

pub fn navigate(executor: &PageExecutor, url: Option<&str>) -> ActionOutcome {
    let Some(url) = url else {
        return reject(executor, NAVIGATE_WITHOUT_URL);
    };
    if !is_web_url(url) {
        return reject(executor, URL_REJECTED);
    }
    executor.log(&format!("→ navigate {url}"));
    if let Err(error) = open_or_navigate(&executor.app, url) {
        return ActionOutcome::Continue {
            observation: format!("navigate failed: {error}"),
        };
    }
    ActionOutcome::Wait {
        observation: format!("navigated to {url}"),
        delay: NAVIGATE_SETTLE,
    }
}

fn reject(executor: &PageExecutor, reason: &str) -> ActionOutcome {
    executor.log(reason);
    ActionOutcome::Continue {
        observation: reason.to_string(),
    }
}

fn open_or_navigate(app: &AppHandle, url: &str) -> tauri::Result<()> {
    let Some(webview) = active_webview(app) else {
        return open_tab(app, url).map(|_| ());
    };
    let parsed = Url::parse(url.trim()).map_err(tauri::Error::InvalidUrl)?;
    webview.navigate(parsed)
}
