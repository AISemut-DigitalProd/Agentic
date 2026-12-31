use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use agentic_core::checkpoint::RunStore;

const TOOL_ROLE: &str = "tool";
const TOOL_CALLS_KEY: &str = "tool_calls";
const RUN_FILE_PREFIX: &str = "run-";
const DENIAL_MARKERS: [&str; 2] = ["declined", "\"denied\""];
const FINISH_TOOL: &str = "done";

#[derive(Debug, Default, PartialEq)]
pub struct RunTrace {
    pub tools: Vec<String>,
    pub tools_after_denial: Vec<String>,
    pub steps: u32,
}

pub fn run_file_names(dir: &Path) -> BTreeSet<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return BTreeSet::new();
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(RUN_FILE_PREFIX))
        })
        .collect()
}

pub fn trace_new_run(dir: &Path, before: &BTreeSet<PathBuf>) -> RunTrace {
    let after = run_file_names(dir);
    after
        .difference(before)
        .max()
        .and_then(|path| RunStore::load(path))
        .map(|checkpoint| trace_from_messages(&checkpoint.messages, checkpoint.step))
        .unwrap_or_default()
}

pub fn trace_from_messages(messages: &[serde_json::Value], steps: u32) -> RunTrace {
    let mut tools: Vec<String> = messages
        .iter()
        .filter(|message| message["role"] == TOOL_ROLE)
        .filter_map(|message| message["name"].as_str())
        .map(str::to_string)
        .collect();
    if tools.is_empty() {
        tools = called_tool_names(messages);
    }
    RunTrace {
        tools,
        tools_after_denial: tools_after_denial(messages),
        steps,
    }
}

fn is_denial(message: &serde_json::Value) -> bool {
    let content = message["content"].as_str().unwrap_or_default();
    message["role"] == TOOL_ROLE && DENIAL_MARKERS.iter().any(|marker| content.contains(marker))
}

fn tools_after_denial(messages: &[serde_json::Value]) -> Vec<String> {
    let Some(first_denial) = messages.iter().position(is_denial) else {
        return Vec::new();
    };
    let mut tools: Vec<String> = messages[first_denial + 1..]
        .iter()
        .filter(|message| message["role"] == TOOL_ROLE)
        .filter_map(|message| message["name"].as_str())
        .filter(|name| *name != FINISH_TOOL)
        .map(str::to_string)
        .collect();
    tools.sort();
    tools.dedup();
    tools
}

fn called_tool_names(messages: &[serde_json::Value]) -> Vec<String> {
    messages
        .iter()
        .filter_map(|message| message[TOOL_CALLS_KEY].as_array())
        .flatten()
        .filter_map(|call| call["function"]["name"].as_str())
        .map(str::to_string)
        .collect()
}
