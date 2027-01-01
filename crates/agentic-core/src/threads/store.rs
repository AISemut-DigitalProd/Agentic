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
