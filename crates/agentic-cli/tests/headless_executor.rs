use std::sync::Arc;

use agentic_cli::headless_executor::{
    HeadlessExecutor, NO_BROWSER_OBSERVATION, NO_RUNTIME_OBSERVATION,
};
use agentic_core::agent::{ActionExecutor, ActionOutcome};
use agentic_core::net::{EMPTY_SEARCH_QUERY, WebCaches};
use agentic_core::settings::AppPaths;
use agentic_core::tools::{headless_tools, is_browser_host_tool, tool_name};
use serde_json::{Value, json};
use tokio::runtime::Runtime;

const CACHED_URL: &str = "https://93.184.216.34/page";
const CACHED_PAGE: &str = "cached page body";
const KEPT_TOOLS: [&str; 6] = [
    "web_extract",
    "web_search",
    "read_file",
    "write_file",
    "done",
    "background_browse",
];
const HIDDEN_TOOLS: [&str; 5] = [
    "click",
    "screenshot",
    "desktop_click",
    "navigate",
    "open_tab",
];

fn caches() -> Arc<WebCaches> {
    let home = tempfile::tempdir().expect("temp dir");
    Arc::new(WebCaches::for_paths(&AppPaths::at(home.path())))
}

fn observation(executor: &mut HeadlessExecutor, action: Value) -> String {
    match executor.execute(&action) {
        ActionOutcome::Continue { observation } => observation,
        other => panic!("unexpected outcome {other:?}"),
    }
}

#[test]
fn headless_tools_hide_the_browser_and_keep_the_rest() {
    let names: Vec<String> = headless_tools()
        .iter()
        .map(|tool| tool_name(tool).to_string())
        .collect();
    for kept in KEPT_TOOLS {
        assert!(names.iter().any(|name| name == kept), "missing {kept}");
    }
    for hidden in HIDDEN_TOOLS {
        assert!(is_browser_host_tool(hidden));
        assert!(!names.iter().any(|name| name == hidden), "leaked {hidden}");
    }
}

#[test]
fn browser_actions_report_that_they_did_not_run() {
    let runtime = Runtime::new().expect("tokio runtime");
    let mut executor = HeadlessExecutor::new(Some(runtime.handle().clone()), caches());
    let text = observation(&mut executor, json!({"action": "click", "ref": "e1"}));
    assert_eq!(text, NO_BROWSER_OBSERVATION);
}

#[test]
fn page_navigation_reports_that_it_did_not_run() {
    let runtime = Runtime::new().expect("tokio runtime");
    let mut executor = HeadlessExecutor::new(Some(runtime.handle().clone()), caches());
    let text = observation(
        &mut executor,
        json!({"action": "navigate", "url": "https://example.com"}),
    );
    assert!(text.contains("web_extract"));
    assert!(text.contains(r#"{"url": "https://example.com"}"#));
    assert!(text.contains("web_search"));
}

#[test]
fn open_tab_without_a_url_gets_the_generic_hint() {
    let runtime = Runtime::new().expect("tokio runtime");
    let mut executor = HeadlessExecutor::new(Some(runtime.handle().clone()), caches());
    let text = observation(&mut executor, json!({"action": "open_tab"}));
    assert_eq!(text, NO_BROWSER_OBSERVATION);
}

#[test]
fn generic_hint_names_the_web_tools() {
    assert!(NO_BROWSER_OBSERVATION.contains("web_extract"));
    assert!(NO_BROWSER_OBSERVATION.contains("web_search"));
}

#[test]
fn empty_search_is_rejected_without_a_request() {
    let runtime = Runtime::new().expect("tokio runtime");
    let mut executor = HeadlessExecutor::new(Some(runtime.handle().clone()), caches());
    let text = observation(&mut executor, json!({"action": "web_search", "query": " "}));
    assert_eq!(text, EMPTY_SEARCH_QUERY);
}

#[test]
fn missing_runtime_is_reported_as_an_error() {
    let mut executor = HeadlessExecutor::new(None, caches());
    let text = observation(
        &mut executor,
        json!({"action": "web_search", "query": "rust"}),
    );
    assert_eq!(text, NO_RUNTIME_OBSERVATION);
}

#[test]
fn a_cached_page_is_served_without_fetching() {
    let home = tempfile::tempdir().expect("temp dir");
    let caches = Arc::new(WebCaches::for_paths(&AppPaths::at(home.path())));
    let runtime = Runtime::new().expect("tokio runtime");
    runtime
        .block_on(
            caches
                .extract
                .get_or_fetch(CACHED_URL, || async { Ok(CACHED_PAGE.to_string()) }),
        )
        .expect("seed cache");
    let mut executor = HeadlessExecutor::new(Some(runtime.handle().clone()), caches);
    let text = observation(
        &mut executor,
        json!({"action": "web_extract", "url": CACHED_URL}),
    );
    assert!(text.contains(CACHED_PAGE), "{text}");
}
