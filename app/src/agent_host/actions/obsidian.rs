use std::path::PathBuf;
use std::time::Instant;

use agentic_core::agent::{ActionOutcome, Observation};
use agentic_core::obsidian::{
    build_vault_graph, read_note, remember_to_vault, resolve_vault_path, run_obsidian_sync,
    search_vault,
};
use agentic_core::settings::load_settings;
use serde_json::Value;
use tauri::Manager;

use super::completion::send_when_ready;
use crate::agent_host::PageExecutor;
use crate::state::AppState;

const MAX_READ_CHARS: usize = 8_000;

fn vault_dir(executor: &PageExecutor) -> PathBuf {
    let settings = load_settings(&executor.app.state::<AppState>().paths);
    resolve_vault_path(&settings.obsidian_vault_path)
}

pub fn obsidian_search(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let query = action["query"].as_str().unwrap_or_default();
    let limit = action["limit"].as_u64().unwrap_or(12).clamp(1, 40) as usize;
    let vault = vault_dir(executor);
    let hits = search_vault(&vault, query, limit);
    let observation = if hits.is_empty() {
        format!("obsidian_search: no matches for '{query}' in {}", vault.display())
    } else {
        hits.iter()
            .map(|h| format!("- [{}] ({}/{}) {} — {}", h.title, h.agent, h.project, h.path, h.snippet))
            .collect::<Vec<_>>()
            .join("\n")
    };
    executor.log(&format!("obsidian_search('{query}') -> {} hits", hits.len()));
    ActionOutcome::Continue { observation }
}

pub fn obsidian_read_note(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let path = action["path"].as_str().unwrap_or_default();
    let vault = vault_dir(executor);
    let observation = match read_note(&vault, path) {
        Ok(text) => text.chars().take(MAX_READ_CHARS).collect(),
        Err(err) => err,
    };
    ActionOutcome::Continue { observation }
}

pub fn obsidian_remember(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let title = action["title"].as_str().unwrap_or_default();
    let content = action["content"].as_str().unwrap_or_default();
    let project = action["project"].as_str().unwrap_or("global");
    let tags: Vec<String> = action["tags"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect();
    let vault = vault_dir(executor);
    let observation = match remember_to_vault(&vault, title, content, project, &tags) {
        Ok(rel) => format!("Saved shared memory to Obsidian: {rel}"),
        Err(err) => format!("obsidian_remember error: {err}"),
    };
    executor.log(&observation);
    ActionOutcome::Continue { observation }
}

pub fn obsidian_sync(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let op = action["op"].as_str().unwrap_or("graph_stats");
    let vault = vault_dir(executor);
    if op == "graph_stats" {
        let g = build_vault_graph(&vault, 120);
        let s = g.stats;
        return ActionOutcome::Continue {
            observation: format!(
                "Obsidian Vault ({}): {} notes, {} shared memories, {} projects, {} agents, {} MCP servers, {} skills ({} graph nodes, {} edges).",
                vault.display(), s.total_notes, s.memories, s.projects, s.agents, s.mcp_servers, s.skills, g.nodes.len(), g.edges.len()
            ),
        };
    }
    executor.log("Syncing Obsidian cross-agent hub...");
    send_when_ready(executor.completions.clone(), async move {
        let msg = tokio::task::spawn_blocking(move || run_obsidian_sync(&vault))
            .await
            .unwrap_or_else(|e| Err(e.to_string()))
            .unwrap_or_else(|e| format!("obsidian_sync error: {e}"));
        Observation::new(msg, Instant::now())
    });
    ActionOutcome::Async
}
