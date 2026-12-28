use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::memory::{MemoryStore, MemoryTarget};
use crate::safety::fence_untrusted_content;
use crate::ui_text;

const HISTORY_LIMIT: usize = 10;
const HISTORY_SINCE: u64 = 0;
const MEMORY_HEADING: &str = "Memory:";
const HISTORY_HEADING: &str = "History:";
const NO_RESULTS: &str = "none";
const MEMORY_LABEL: &str = "memory";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn memory_search(&mut self, action: &Value) -> ActionOutcome {
        let query = action["query"].as_str().unwrap_or_default();
        let (memory, history) = self
            .memory
            .as_ref()
            .map(|store| (memory_lines(store, query), history_lines(store, query)))
            .unwrap_or_default();
        let count = (memory.len() + history.len()).to_string();
        self.ui.log(&ui_text::render(
            ui_text::MEMORY_SEARCH_LOG,
            &[("query", query), ("count", &count)],
        ));
        let sections: Vec<String> = [(MEMORY_HEADING, memory), (HISTORY_HEADING, history)]
            .into_iter()
            .filter(|(_, lines)| !lines.is_empty())
            .map(|(heading, lines)| format!("{heading}\n{}", lines.join("\n")))
            .collect();
        let body = if sections.is_empty() {
            NO_RESULTS.to_string()
        } else {
            sections.join("\n\n")
        };
        ActionOutcome::Continue {
            observation: fence_untrusted_content(
                MEMORY_LABEL,
                &format!("Memory results for “{query}”:\n{body}"),
            ),
        }
    }
}

fn memory_lines(store: &MemoryStore, query: &str) -> Vec<String> {
    let needle = query.trim().to_lowercase();
    let mut entries = store.list(MemoryTarget::Memory);
    entries.extend(store.list(MemoryTarget::User));
    entries
        .into_iter()
        .filter(|entry| needle.is_empty() || entry.to_lowercase().contains(&needle))
        .map(|entry| format!("- {entry}"))
        .collect()
}

fn history_lines(store: &MemoryStore, query: &str) -> Vec<String> {
    store
        .visit_history()
        .since(HISTORY_SINCE, query, HISTORY_LIMIT)
        .into_iter()
        .map(|visit| format!("- {} <{}>", visit.title, visit.url))
        .collect()
}
