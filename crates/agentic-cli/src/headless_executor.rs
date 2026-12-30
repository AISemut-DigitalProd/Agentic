use agentic_core::agent::{ActionExecutor, ActionOutcome, AgentUi};
use agentic_core::net::{
    DDG_SEARCH_ENDPOINT, DEFAULT_SEARCH_LIMIT, EMPTY_SEARCH_QUERY, FetchPolicy,
    INVALID_EXTRACT_URL, valid_extract_url, web_extract_report, web_search_report,
};
use agentic_core::tools::ACTION_KEY;
use serde_json::Value;
use tokio::runtime::Handle;

use crate::stderr_ui::StderrUi;

pub const NO_BROWSER_OBSERVATION: &str = "Error: this action needs the browser or desktop, which is not available in headless mode. It did not run. Use file, code or web tools instead, or tell the user it cannot be done here.";
pub const PAGE_AS_TEXT_NOTE: &str = "Headless mode: the page was fetched as plain text. There is no interactive browser, so clicking and typing are not available.";
pub const NO_RUNTIME_OBSERVATION: &str = "Error: web access is not available in this run.";

pub struct HeadlessExecutor {
    runtime: Option<Handle>,
}

impl HeadlessExecutor {
    pub fn new(runtime: Option<Handle>) -> Self {
        Self { runtime }
    }

    fn search(&self, runtime: &Handle, action: &Value) -> String {
        let query = action["query"].as_str().unwrap_or_default().trim();
        if query.is_empty() {
            return EMPTY_SEARCH_QUERY.to_string();
        }
        let limit = action["limit"].as_u64().unwrap_or(DEFAULT_SEARCH_LIMIT) as usize;
        StderrUi.log(&format!("🌐 web_search: {query}"));
        runtime.block_on(web_search_report(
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
        runtime.block_on(web_extract_report(url, &FetchPolicy::public()))
    }

    fn observe(&self, action: &Value) -> String {
        let name = action[ACTION_KEY].as_str().unwrap_or_default();
        let Some(runtime) = self.runtime.as_ref() else {
            return NO_RUNTIME_OBSERVATION.to_string();
        };
        match name {
            "web_search" => self.search(runtime, action),
            "web_extract" | "background_browse" => self.extract(runtime, action),
            "navigate" | "open_tab" => {
                format!("{PAGE_AS_TEXT_NOTE}\n{}", self.extract(runtime, action))
            }
            _ => NO_BROWSER_OBSERVATION.to_string(),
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
