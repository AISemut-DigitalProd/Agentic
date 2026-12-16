use std::time::Duration;

use agentic_core::agent::{ActionOutcome, NO_ACTIVE_TAB};
use agentic_core::tools::Risk;
use serde_json::Value;
use tauri::{AppHandle, Url};
use webkit2gtk::WebViewExt;

use super::page::page_host;
use super::tabs::{host_of, not_approved};
use super::{active_page, ok_summary};
use crate::agent_host::{PageExecutor, is_web_url};
use crate::tabs::{active_webview, open_tab};

pub const NAVIGATE_SETTLE: Duration = Duration::from_millis(2500);
const BACK_SETTLE: Duration = Duration::from_millis(2000);
const WAIT_FOR_DEFAULT_MS: u64 = 1200;
const WAIT_FOR_MIN_MS: u64 = 200;
const WAIT_FOR_MAX_MS: u64 = 8000;
const NAVIGATE_WITHOUT_URL: &str = "navigate action without url.";
const URL_REJECTED: &str = "URL rejected (http/https only).";

pub fn navigate(executor: &PageExecutor, url: Option<&str>) -> ActionOutcome {
    let Some(url) = url else {
        return reject(executor, NAVIGATE_WITHOUT_URL);
    };
    if !is_web_url(url) {
        return reject(executor, URL_REJECTED);
    }
    let target_host = host_of(url);
    let current_host = active_page(executor)
        .map(|w| page_host(&w))
        .unwrap_or_default();
    if target_host != current_host
        && !executor.consent(Risk::Write, "browser.navigate", &target_host)
    {
        return not_approved("browser.navigate");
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

pub fn back(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    executor.log("→ back");
    let Some(webview) = active_page(executor) else {
        return ActionOutcome::Stop {
            reason: NO_ACTIVE_TAB.into(),
        };
    };
    let _ = webview.with_webview(|platform| platform.inner().go_back());
    ActionOutcome::Wait {
        observation: ok_summary(action),
        delay: BACK_SETTLE,
    }
}

pub fn wait_for(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let ms = action["ms"]
        .as_u64()
        .unwrap_or(WAIT_FOR_DEFAULT_MS)
        .clamp(WAIT_FOR_MIN_MS, WAIT_FOR_MAX_MS);
    executor.log(&format!("→ wait {ms} ms"));
    ActionOutcome::Wait {
        observation: ok_summary(action),
        delay: Duration::from_millis(ms),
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
