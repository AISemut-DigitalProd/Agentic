use std::collections::HashSet;

use agentic_core::tools::{
    CORE_TOOLS, MAX_SEARCH_MATCHES, TOOL_SEARCH, agent_tools, find_tools, is_schema_tool,
    tool_name, visible_tools,
};
use serde_json::Value;

const MAX_VISIBLE_SHARE_PERCENT: usize = 40;
const PERCENT: usize = 100;

fn names(tools: &[Value]) -> Vec<String> {
    tools
        .iter()
        .map(|tool| tool_name(tool).to_string())
        .collect()
}

fn serialized_len(tools: &[Value]) -> usize {
    serde_json::to_string(tools).unwrap().len()
}

#[test]
fn every_core_tool_exists_in_the_catalog() {
    for name in CORE_TOOLS {
        assert!(is_schema_tool(name), "{name} is not a schema tool");
    }
}

#[test]
fn visible_tools_cut_the_schema_by_at_least_sixty_percent() {
    let all = agent_tools();
    let visible = visible_tools(&all, &HashSet::new());
    let full = serialized_len(&all);
    let shown = serialized_len(&visible);
    assert!(
        shown * PERCENT <= full * MAX_VISIBLE_SHARE_PERCENT,
        "visible {shown} bytes vs full {full} bytes"
    );
}

#[test]
fn deferred_tools_are_listed_in_the_tool_search_catalog() {
    let visible = visible_tools(&agent_tools(), &HashSet::new());
    let search = visible
        .iter()
        .find(|tool| tool_name(tool) == TOOL_SEARCH)
        .expect("tool_search is offered");
    let catalog = search["function"]["description"].as_str().unwrap();
    assert!(catalog.contains("export_pdf:"));
    assert!(!names(&visible).contains(&"export_pdf".to_string()));
}

#[test]
fn loaded_tools_become_visible() {
    let loaded = HashSet::from(["export_pdf".to_string()]);
    let visible = names(&visible_tools(&agent_tools(), &loaded));
    assert!(visible.contains(&"export_pdf".to_string()));
    assert!(visible.contains(&"click".to_string()));
}

#[test]
fn empty_tool_list_stays_empty() {
    assert!(visible_tools(&[], &HashSet::new()).is_empty());
}

#[test]
fn select_query_returns_exact_tools() {
    let found = names(&find_tools(&agent_tools(), "select:export_pdf, run_code"));
    assert_eq!(
        found,
        vec!["export_pdf".to_string(), "run_code".to_string()]
    );
}

#[test]
fn keyword_query_ranks_and_caps_matches() {
    let found = find_tools(&agent_tools(), "pdf export");
    assert!(!found.is_empty() && found.len() <= MAX_SEARCH_MATCHES);
    assert_eq!(tool_name(&found[0]), "export_pdf");
}
