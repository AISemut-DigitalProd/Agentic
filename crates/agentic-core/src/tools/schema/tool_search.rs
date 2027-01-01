use std::collections::HashSet;

use serde_json::{Value, json};

use super::builder::tool;

pub const TOOL_SEARCH: &str = "tool_search";
pub const SELECT_PREFIX: &str = "select:";
pub const MAX_SEARCH_MATCHES: usize = 5;
const CATALOG_SUMMARY_CHARS: usize = 50;
const SENTENCE_END: &str = ". ";
const TOOL_SEARCH_INTRO: &str = "Load the full schema of tools that are not listed yet, then call them by name. Query \"select:name1,name2\" for exact names or keywords to search. You may also call a listed name directly. Deferred tools:";

pub const CORE_TOOLS: [&str; 33] = [
    "plan",
    "milestone_update",
    "todo",
    "click",
    "type",
    "press",
    "scroll",
    "select",
    "batch",
    "navigate",
    "open_tab",
    "switch_tab",
    "wait_for",
    "screenshot",
    "inspect_visual",
    "web_search",
    "web_extract",
    "memory_search",
    "remember",
    "use_skill",
    "read_file",
    "write_file",
    "patch_file",
    "list_dir",
    "search_files",
    "terminal",
    "repo_map",
    "apply_multi_patch",
    "render_html",
    "render_openui",
    "need_continuation",
    "ask_user",
    "done",
];

pub fn tool_name(tool: &Value) -> &str {
    tool["function"]["name"].as_str().unwrap_or_default()
}

pub fn is_core_tool(name: &str) -> bool {
    name == TOOL_SEARCH || CORE_TOOLS.contains(&name)
}

fn is_visible(name: &str, loaded: &HashSet<String>) -> bool {
    is_core_tool(name) || loaded.contains(name)
}

pub fn visible_tools(all: &[Value], loaded: &HashSet<String>) -> Vec<Value> {
    let (mut shown, deferred): (Vec<Value>, Vec<Value>) = all
        .iter()
        .cloned()
        .partition(|tool| is_visible(tool_name(tool), loaded));
    if !deferred.is_empty() {
        shown.push(tool_search_tool(&deferred));
    }
    shown
}

fn catalog_line(tool: &Value) -> String {
    let description = tool["function"]["description"].as_str().unwrap_or_default();
    let sentence = description.split(SENTENCE_END).next().unwrap_or_default();
    let summary: String = sentence.chars().take(CATALOG_SUMMARY_CHARS).collect();
    format!("{}: {summary}", tool_name(tool))
}

fn tool_search_tool(deferred: &[Value]) -> Value {
    let catalog: Vec<String> = deferred.iter().map(catalog_line).collect();
    tool(
        TOOL_SEARCH,
        &format!("{TOOL_SEARCH_INTRO}\n{}", catalog.join("\n")),
        json!({
            "query": { "type": "string", "description": "select:name1,name2 or keywords" }
        }),
        &["query"],
    )
}

fn keyword_score(tool: &Value, words: &[String]) -> usize {
    let haystack =
        format!("{} {}", tool_name(tool), tool["function"]["description"]).to_lowercase();
    words
        .iter()
        .filter(|word| haystack.contains(word.as_str()))
        .count()
}

pub fn find_tools(all: &[Value], query: &str) -> Vec<Value> {
    let query = query.trim();
    if let Some(names) = query.strip_prefix(SELECT_PREFIX) {
        let wanted: HashSet<&str> = names.split(',').map(str::trim).collect();
        return all
            .iter()
            .filter(|tool| wanted.contains(tool_name(tool)))
            .cloned()
            .collect();
    }
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let mut scored: Vec<(usize, &Value)> = all
        .iter()
        .map(|tool| (keyword_score(tool, &words), tool))
        .filter(|(score, _)| *score > 0)
        .collect();
    scored.sort_by_key(|scored_tool| std::cmp::Reverse(scored_tool.0));
    scored
        .into_iter()
        .take(MAX_SEARCH_MATCHES)
        .map(|(_, tool)| tool.clone())
        .collect()
}
