use std::time::Duration;

use agentic_core::agent::{ActionOutcome, NO_ACTIVE_TAB};
use serde_json::Value;
use tauri::{AppHandle, Url};
#[cfg(target_os = "linux")]
use webkit2gtk::WebViewExt;

use super::{active_page, ok_summary};
use crate::agent_host::{PageExecutor, is_web_url};
use crate::tabs::{agent_webview, open_tab, pin_agent_tab};

pub const NAVIGATE_SETTLE: Duration = Duration::from_millis(2500);
const BACK_SETTLE: Duration = Duration::from_millis(2000);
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

pub fn back(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    executor.log("→ back");
    let Some(webview) = active_page(executor) else {
        return ActionOutcome::Stop {
            reason: NO_ACTIVE_TAB.into(),
        };
    };
    #[cfg(target_os = "linux")]
    let _ = webview.with_webview(|platform| platform.inner().go_back());
    #[cfg(target_os = "macos")]
    let _ = webview.with_webview(|platform| unsafe {
        let view = &*(platform.inner() as *const objc2_web_kit::WKWebView);
        let _ = view.goBack();
    });
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let _ = webview;
    ActionOutcome::Wait {
        observation: ok_summary(action),
        delay: BACK_SETTLE,
    }
}

fn reject(executor: &PageExecutor, reason: &str) -> ActionOutcome {
    executor.log(reason);
    ActionOutcome::Continue {
        observation: reason.to_string(),
    }
}

fn open_or_navigate(app: &AppHandle, url: &str) -> tauri::Result<()> {
    let Some(webview) = agent_webview(app) else {
        return open_tab(app, url).map(|id| pin_agent_tab(app, id));
    };
    let parsed = Url::parse(url.trim()).map_err(tauri::Error::InvalidUrl)?;
    webview.navigate(parsed)
}
