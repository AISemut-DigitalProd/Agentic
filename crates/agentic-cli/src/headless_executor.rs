use std::sync::Arc;

use agentic_core::agent::{ActionExecutor, ActionOutcome, AgentUi};
use agentic_core::net::{
    DDG_SEARCH_ENDPOINT, DEFAULT_SEARCH_LIMIT, EMPTY_SEARCH_QUERY, FetchPolicy,
    INVALID_EXTRACT_URL, WebCaches, cached_web_extract_report, cached_web_search_report,
    valid_extract_url,
};
use agentic_core::tools::ACTION_KEY;
use serde_json::Value;
use tokio::runtime::Handle;

use crate::stderr_ui::StderrUi;

pub const NO_BROWSER_OBSERVATION: &str = "Error: there is no browser or desktop in this headless run, so this action did not run. To read a page call web_extract with {\"url\": \"<page url>\"}; to find pages call web_search with {\"query\": \"<text>\"}. Otherwise use file or code tools, or tell the user it cannot be done here.";
const WEB_ACTIONS: [&str; 3] = ["web_search", "web_extract", "background_browse"];
const PAGE_ACTIONS: [&str; 2] = ["navigate", "open_tab"];
pub const NO_RUNTIME_OBSERVATION: &str = "Error: web access is not available in this run.";

pub struct HeadlessExecutor {
    runtime: Option<Handle>,
    caches: Arc<WebCaches>,
}

impl HeadlessExecutor {
    pub fn new(runtime: Option<Handle>, caches: Arc<WebCaches>) -> Self {
        Self { runtime, caches }
    }

    fn search(&self, runtime: &Handle, action: &Value) -> String {
        let query = action["query"].as_str().unwrap_or_default().trim();
        if query.is_empty() {
            return EMPTY_SEARCH_QUERY.to_string();
        }
        let limit = action["limit"].as_u64().unwrap_or(DEFAULT_SEARCH_LIMIT) as usize;
        StderrUi.log(&format!("🌐 web_search: {query}"));
        runtime.block_on(cached_web_search_report(
            &self.caches.search,
            DDG_SEARCH_ENDPOINT,
            query,
            limit,
            &FetchPolicy::public(),
        ))
    }

    fn extract(&self, runtime: &Handle, action: &Value) -> String {
        let url = action["url"].as_str().unwrap_or_default().trim();
        if !valid_extract_url(url) {
            return INVALID_EXTRACT_URL.to_string();
        }
        StderrUi.log(&format!("📄 web_extract: {url}"));
        runtime.block_on(cached_web_extract_report(
            &self.caches.extract,
            url,
            &FetchPolicy::public(),
        ))
    }

    fn no_browser_observation(action: &Value) -> String {
        let name = action[ACTION_KEY].as_str().unwrap_or_default();
        let url = action["url"].as_str().unwrap_or_default().trim();
        if PAGE_ACTIONS.contains(&name) && valid_extract_url(url) {
            return format!(
                "Error: there is no browser in this headless run, so {name} did not run. Read this page instead by calling web_extract with {{\"url\": \"{url}\"}}; use web_search with {{\"query\": \"<text>\"}} to find pages."
            );
        }
        NO_BROWSER_OBSERVATION.to_string()
    }

    fn observe(&self, action: &Value) -> String {
        let name = action[ACTION_KEY].as_str().unwrap_or_default();
        if !WEB_ACTIONS.contains(&name) {
            return Self::no_browser_observation(action);
        }
        let Some(runtime) = self.runtime.as_ref() else {
            return NO_RUNTIME_OBSERVATION.to_string();
        };
        match name {
            "web_search" => self.search(runtime, action),
            _ => self.extract(runtime, action),
        }
    }
}

impl ActionExecutor for HeadlessExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        ActionOutcome::Continue {
            observation: self.observe(action),
        }
    }
}
