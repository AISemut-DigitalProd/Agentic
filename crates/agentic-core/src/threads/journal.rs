use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;

use serde_json::{Value, json};

const PRIVATE_FILE_MODE: u32 = 0o600;
const TEXT_KEY: &str = "text";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Journal {
    path: PathBuf,
}

impl Journal {
    pub fn at(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn append_text(&self, text: &str) {
        if text.trim().is_empty() {
            return;
        }
        self.append(&json!({ TEXT_KEY: text }));
    }

    pub fn append(&self, record: &Value) {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).ok();
        }
        let opened = OpenOptions::new()
            .create(true)
            .append(true)
            .mode(PRIVATE_FILE_MODE)
            .open(&self.path);
        if let Ok(mut file) = opened {
            writeln!(file, "{record}").ok();
        }
    }

    pub fn recent_texts(&self, limit: usize) -> Vec<String> {
        let body = fs::read_to_string(&self.path).unwrap_or_default();
        let mut texts: Vec<String> = body
            .lines()
            .rev()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .filter_map(|value| value[TEXT_KEY].as_str().map(str::to_string))
            .take(limit)
            .collect();
        texts.reverse();
        texts
    }
}
