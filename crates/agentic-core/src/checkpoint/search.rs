use std::path::Path;

use serde_json::Value;

use super::run_checkpoint::RunCheckpoint;
use super::store::RunStore;

pub const SNIPPET_CHARS: usize = 220;
const SYSTEM_ROLE: &str = "system";
const DONE_STATUS: &str = "done";
const UNFINISHED_STATUS: &str = "unfinished";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionHit {
    pub id: String,
    pub task: String,
    pub status: String,
    pub snippet: String,
}

impl RunStore {
    pub fn search(&self, query: &str, limit: usize) -> Vec<SessionHit> {
        let query = query.trim().to_lowercase();
        if query.is_empty() {
            return Vec::new();
        }
        let terms: Vec<&str> = query.split_whitespace().collect();
        self.runs_newest_first()
            .into_iter()
            .filter_map(|(path, run)| match_run(&path, &run, &query, &terms))
            .take(limit)
            .collect()
    }
}

fn match_run(path: &Path, run: &RunCheckpoint, query: &str, terms: &[&str]) -> Option<SessionHit> {
    let snippet = run
        .messages
        .iter()
        .filter(|message| message["role"] != SYSTEM_ROLE)
        .map(message_text)
        .find(|text| contains_all(text, terms))
        .or_else(|| {
            run.task
                .to_lowercase()
                .contains(query)
                .then(|| run.task.clone())
        })?;
    Some(SessionHit {
        id: session_id(path),
        task: run.task.clone(),
        status: status(run).to_string(),
        snippet: snippet.chars().take(SNIPPET_CHARS).collect(),
    })
}

fn message_text(message: &Value) -> String {
    match &message["content"] {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join(" "),
        _ => String::new(),
    }
}

fn contains_all(text: &str, terms: &[&str]) -> bool {
    let lower = text.to_lowercase();
    terms.iter().all(|term| lower.contains(term))
}

fn session_id(path: &Path) -> String {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default()
        .to_string()
}

fn status(run: &RunCheckpoint) -> &'static str {
    if run.done {
        DONE_STATUS
    } else {
        UNFINISHED_STATUS
    }
}
