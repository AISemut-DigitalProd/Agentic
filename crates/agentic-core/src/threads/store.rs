use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::file_cache::FileCache;
use crate::output::AgentOutput;
use crate::replay::{is_resume_title, resume_instruction};
use crate::settings::{create_private_dir, write_private};
use crate::title::{TitleSource, derive_title};
use crate::todo::TodoItem;

const THREAD_EXTENSION: &str = "json";

static SUMMARY_CACHE: LazyLock<FileCache<Option<ThreadSummary>>> = LazyLock::new(FileCache::new);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThreadTokens {
    pub input: u64,
    pub output: u64,
    pub cache: u64,
}

impl ThreadTokens {
    pub fn add(&mut self, input: u64, output: u64, cache: u64) {
        self.input = self.input.saturating_add(input);
        self.output = self.output.saturating_add(output);
        self.cache = self.cache.saturating_add(cache);
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentThread {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub title_source: Option<TitleSource>,
    pub created_at: u64,
    pub updated_at: u64,
    pub logs: Vec<String>,
    pub outputs: Vec<AgentOutput>,
    pub messages: Vec<Value>,
    #[serde(default)]
    pub todos: Vec<TodoItem>,
    #[serde(default)]
    pub todo_revision: u64,
    #[serde(default)]
    pub tokens: ThreadTokens,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreadSummary {
    pub id: String,
    pub title: String,
    pub updated_at: u64,
    pub output_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadStore {
    dir: PathBuf,
}

impl ThreadStore {
    pub fn at(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn save(&self, thread: &AgentThread) -> Result<(), String> {
        if !is_safe_id(&thread.id) {
            return Err(format!("Invalid thread id: {}", thread.id));
        }
        create_private_dir(&self.dir).map_err(|error| error.to_string())?;
        let body = serde_json::to_string(thread).map_err(|error| error.to_string())?;
        write_private(&self.file(&thread.id), &body).map_err(|error| error.to_string())
    }

    pub fn load(&self, id: &str) -> Option<AgentThread> {
        if !is_safe_id(id) {
            return None;
        }
        let body = fs::read_to_string(self.file(id)).ok()?;
        serde_json::from_str(&body).ok()
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        if !is_safe_id(id) {
            return Err(format!("Invalid thread id: {id}"));
        }
        let file = self.file(id);
        SUMMARY_CACHE.forget(&file);
        fs::remove_file(file).map_err(|error| error.to_string())
    }

    pub fn summaries(&self) -> Vec<ThreadSummary> {
        let mut summaries: Vec<ThreadSummary> = fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| cached_summary(&entry.path()))
            .collect();
        summaries.sort_by_key(|summary| std::cmp::Reverse(summary.updated_at));
        summaries
    }

    pub fn find_id_by_prompt(&self, prompt: &str) -> Option<String> {
        let needle = normalize_prompt(prompt);
        if needle.is_empty() {
            return None;
        }
        let mut threads: Vec<AgentThread> = fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let body = fs::read_to_string(entry.path()).ok()?;
                serde_json::from_str::<AgentThread>(&body).ok()
            })
            .collect();
        threads.sort_by_key(|thread| std::cmp::Reverse(thread.updated_at));
        if let Some(found) = threads.iter().find(|t| thread_starts_with_prompt(t, &needle)) {
            return Some(found.id.clone());
        }
        threads
            .iter()
            .find(|t| thread_contains_prompt(t, &needle))
            .map(|t| t.id.clone())
    }

    fn file(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.{THREAD_EXTENSION}"))
    }
}

fn cached_summary(path: &Path) -> Option<ThreadSummary> {
    SUMMARY_CACHE.get_or_load(path, || read_summary(path))
}

fn read_summary(path: &Path) -> Option<ThreadSummary> {
    let body = fs::read_to_string(path).ok()?;
    let thread = serde_json::from_str::<AgentThread>(&body).ok()?;
    Some(ThreadSummary {
        output_count: thread.outputs.len(),
        title: summary_title(&thread),
        id: thread.id,
        updated_at: thread.updated_at,
    })
}

fn summary_title(thread: &AgentThread) -> String {
    if !is_resume_title(&thread.title) {
        return thread.title.clone();
    }
    thread
        .messages
        .iter()
        .find(|message| message["role"] == "user")
        .and_then(|message| message["content"].as_str())
        .and_then(resume_instruction)
        .and_then(derive_title)
        .unwrap_or_else(|| thread.title.clone())
}

fn is_safe_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn normalize_prompt(text: &str) -> String {
    let trimmed = text.trim();
    let unwrapped = resume_instruction(trimmed).unwrap_or(trimmed);
    unwrapped
        .strip_prefix("▶ ")
        .unwrap_or(unwrapped)
        .strip_prefix("Task: ")
        .unwrap_or_else(|| unwrapped.strip_prefix("▶ ").unwrap_or(unwrapped))
        .trim()
        .to_lowercase()
}

fn user_message_prompt(message: &Value) -> Option<String> {
    if message["role"].as_str() != Some("user") {
        return None;
    }
    let text = message["content"].as_str()?;
    let norm = normalize_prompt(text);
    (!norm.is_empty()).then_some(norm)
}

fn log_user_prompt(line: &str) -> Option<String> {
    let text = line.strip_prefix("▶ ")?;
    let norm = normalize_prompt(text);
    (!norm.is_empty()).then_some(norm)
}

fn thread_starts_with_prompt(thread: &AgentThread, needle: &str) -> bool {
    thread
        .logs
        .iter()
        .find_map(|line| log_user_prompt(line))
        .is_some_and(|first| first == needle)
        || thread
            .messages
            .iter()
            .find_map(user_message_prompt)
            .is_some_and(|first| first == needle)
}

fn thread_contains_prompt(thread: &AgentThread, needle: &str) -> bool {
    thread
        .logs
        .iter()
        .filter_map(|line| log_user_prompt(line))
        .any(|p| p == needle)
        || thread
            .messages
            .iter()
            .filter_map(user_message_prompt)
            .any(|p| p == needle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn find_id_by_prompt_prefers_newest_matching_thread() {
        let dir = std::env::temp_dir().join(format!("mochi_find_prompt_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let store = ThreadStore::at(dir.clone());
        store
            .save(&AgentThread {
                id: "old".into(),
                title: "Old".into(),
                updated_at: 100,
                logs: vec!["▶ perbaiki game pacman".into()],
                messages: vec![json!({"role": "user", "content": "Task: perbaiki game pacman"})],
                ..AgentThread::default()
            })
            .unwrap();
        store
            .save(&AgentThread {
                id: "new".into(),
                title: "New".into(),
                updated_at: 200,
                logs: vec!["▶ Perbaiki game Pacman".into()],
                messages: vec![json!({"role": "user", "content": "Perbaiki game Pacman"})],
                ..AgentThread::default()
            })
            .unwrap();
        store
            .save(&AgentThread {
                id: "follow".into(),
                title: "Follow".into(),
                updated_at: 150,
                logs: vec!["▶ awal".into(), "▶ lanjutan khusus".into()],
                messages: vec![],
                ..AgentThread::default()
            })
            .unwrap();

        assert_eq!(store.find_id_by_prompt("perbaiki game pacman").as_deref(), Some("new"));
        assert_eq!(store.find_id_by_prompt("lanjutan khusus").as_deref(), Some("follow"));
        assert_eq!(store.find_id_by_prompt("tidak ada"), None);
        let _ = fs::remove_dir_all(&dir);
    }
}
