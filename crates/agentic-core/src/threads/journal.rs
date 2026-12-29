use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;

use serde_json::{Value, json};

const PRIVATE_FILE_MODE: u32 = 0o600;
const TEXT_KEY: &str = "text";
const INITIAL_TAIL_BYTES: u64 = 16 * 1024;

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
        let Ok(mut file) = fs::File::open(&self.path) else {
            return Vec::new();
        };
        let total = file.metadata().map(|meta| meta.len()).unwrap_or_default();
        let mut window = INITIAL_TAIL_BYTES;
        loop {
            let whole_file = window >= total;
            let tail = read_tail(&mut file, total, window).unwrap_or_default();
            let mut texts = texts_newest_first(&tail, whole_file, limit);
            if texts.len() >= limit || whole_file {
                texts.reverse();
                return texts;
            }
            window = window.saturating_mul(2);
        }
    }
}

fn read_tail(file: &mut fs::File, total: u64, window: u64) -> std::io::Result<Vec<u8>> {
    let start = total.saturating_sub(window);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.take(window).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn texts_newest_first(tail: &[u8], whole_file: bool, limit: usize) -> Vec<String> {
    let mut lines = tail.split(|byte| *byte == b'\n');
    if !whole_file {
        lines.next();
    }
    let complete: Vec<&[u8]> = lines.collect();
    complete
        .into_iter()
        .rev()
        .filter_map(|line| serde_json::from_slice::<Value>(line).ok())
        .filter_map(|value| value[TEXT_KEY].as_str().map(str::to_string))
        .take(limit)
        .collect()
}
