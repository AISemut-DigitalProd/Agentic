use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::memory::{MemoryStore, MemoryTarget};

const DEFAULT_SESSION_LIMIT: u64 = 5;
const MIN_SESSION_LIMIT: u64 = 1;
const MAX_SESSION_LIMIT: u64 = 20;
const HISTORY_LIMIT: usize = 10;
const HISTORY_SINCE: u64 = 0;
const MEMORY_HEADING: &str = "Memory:";
const HISTORY_HEADING: &str = "History:";
const NO_RESULTS: &str = "none";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn memory_search(&mut self, action: &Value) -> ActionOutcome {
        let query = action["query"].as_str().unwrap_or_default();
        let (memory, history) = self
            .memory
            .as_ref()
            .map(|store| (memory_lines(store, query), history_lines(store, query)))
            .unwrap_or_default();
        self.ui.log(&format!(
            "🔎 memory_search “{query}” → {} hasil",
            memory.len() + history.len()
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
            observation: format!("Memory results for “{query}”:\n{body}"),
        }
    }

    pub(super) fn session_search(&mut self, action: &Value) -> ActionOutcome {
        let query = action["query"].as_str().unwrap_or_default();
        let limit = action["limit"]
            .as_u64()
            .unwrap_or(DEFAULT_SESSION_LIMIT)
            .clamp(MIN_SESSION_LIMIT, MAX_SESSION_LIMIT) as usize;
        let hits = self
            .runs
            .as_ref()
            .map(|runs| runs.search(query, limit))
            .unwrap_or_default();
        self.ui.log(&format!(
            "🔎 session_search('{query}'): {} hasil",
            hits.len()
        ));
        let observation = if hits.is_empty() {
            format!("Tidak ada sesi agent yang cocok dengan '{query}'.")
        } else {
            hits.iter()
                .map(|hit| {
                    format!(
                        "[{}] ({}) {} — {}",
                        hit.id, hit.status, hit.task, hit.snippet
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        ActionOutcome::Continue { observation }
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
