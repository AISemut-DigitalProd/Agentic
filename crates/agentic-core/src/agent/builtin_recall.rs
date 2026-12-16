use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::memory::MemoryTarget;

const DEFAULT_SESSION_LIMIT: u64 = 5;
const MIN_SESSION_LIMIT: u64 = 1;
const MAX_SESSION_LIMIT: u64 = 20;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn memory_search(&mut self, action: &Value) -> ActionOutcome {
        let query = action["query"].as_str().unwrap_or_default();
        let needle = query.trim().to_lowercase();
        let memory: Vec<String> = self
            .memory
            .as_ref()
            .map(|store| {
                let mut all = store.list(MemoryTarget::Memory);
                all.extend(store.list(MemoryTarget::User));
                all
            })
            .unwrap_or_default()
            .into_iter()
            .filter(|entry| needle.is_empty() || entry.to_lowercase().contains(&needle))
            .map(|entry| format!("- {entry}"))
            .collect();
        self.ui.log(&format!(
            "🔎 memory_search “{query}” → {} hasil",
            memory.len()
        ));
        let body = if memory.is_empty() {
            "none".to_string()
        } else {
            format!("Memory:\n{}", memory.join("\n"))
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
