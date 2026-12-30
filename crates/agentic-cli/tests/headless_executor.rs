use agentic_cli::headless_executor::{
    HeadlessExecutor, NO_BROWSER_OBSERVATION, NO_RUNTIME_OBSERVATION,
};
use agentic_core::agent::{ActionExecutor, ActionOutcome};
use agentic_core::net::EMPTY_SEARCH_QUERY;
use agentic_core::tools::{headless_tools, is_browser_host_tool, tool_name};
use serde_json::{Value, json};
use tokio::runtime::Runtime;

const KEPT_TOOLS: [&str; 5] = ["navigate", "web_search", "read_file", "write_file", "done"];
const HIDDEN_TOOLS: [&str; 3] = ["click", "screenshot", "desktop_click"];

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
    let mut executor = HeadlessExecutor::new(Some(runtime.handle().clone()));
    let text = observation(&mut executor, json!({"action": "click", "ref": "e1"}));
    assert_eq!(text, NO_BROWSER_OBSERVATION);
}

#[test]
fn empty_search_is_rejected_without_a_request() {
    let runtime = Runtime::new().expect("tokio runtime");
    let mut executor = HeadlessExecutor::new(Some(runtime.handle().clone()));
    let text = observation(&mut executor, json!({"action": "web_search", "query": " "}));
    assert_eq!(text, EMPTY_SEARCH_QUERY);
}

#[test]
fn missing_runtime_is_reported_as_an_error() {
    let mut executor = HeadlessExecutor::new(None);
    let text = observation(
        &mut executor,
        json!({"action": "web_search", "query": "rust"}),
    );
    assert_eq!(text, NO_RUNTIME_OBSERVATION);
}
