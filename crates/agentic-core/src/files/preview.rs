use std::fs::File;
use std::io::Read;

use serde_json::{Value, json};

use super::jail::resolve_under;
use super::snapshot::snapshot;
use super::workspace::FileTools;

const PREVIEW_BYTES: u64 = 96 * 1024;
const BINARY_PROBE_BYTES: usize = 4096;
const MAX_PREVIEW_LINES: usize = 100;
const MAX_LINE_CHARS: usize = 600;

impl FileTools {
    pub fn list_workspace_files(&self, session_id: &str) -> Vec<Value> {
        let Ok(dir) = self.session_dir(session_id) else {
            return Vec::new();
        };
        let mut files: Vec<Value> = snapshot(&dir)
            .into_iter()
            .map(|(path, (modified, size))| {
                json!({ "path": path, "bytes": size, "modified": modified })
            })
            .collect();
        files.sort_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
        files
    }

    pub fn read_file_preview(
        &self,
        session_id: &str,
        filename: &str,
        max_lines: usize,
    ) -> Result<String, String> {
        self.read_file_preview_inner(None, session_id, filename, max_lines)
    }

    pub fn read_file_preview_as(
        &self,
        agent: &str,
        session_id: &str,
        filename: &str,
        max_lines: usize,
    ) -> Result<String, String> {
        self.read_file_preview_inner(Some(agent), session_id, filename, max_lines)
    }

    fn read_file_preview_inner(
        &self,
        agent: Option<&str>,
        session_id: &str,
        filename: &str,
        max_lines: usize,
    ) -> Result<String, String> {
        let dir = self.session_dir(session_id)?;
        let path = resolve_under(&dir, filename)?;
        if !path.is_file() {
            return Err(format!("File not found: {filename}"));
        }
        let mut bytes = Vec::new();
        File::open(&path)
            .and_then(|file| file.take(PREVIEW_BYTES).read_to_end(&mut bytes))
            .map_err(|error| format!("Failed to read {filename}: {error}"))?;
        if bytes.iter().take(BINARY_PROBE_BYTES).any(|byte| *byte == 0) {
            return Err(format!("{filename} looks like a binary file."));
        }
        if let Some(agent) = agent {
            self.file_state.record_read(agent, &path);
        }
        Ok(numbered_preview(
            &String::from_utf8_lossy(&bytes),
            max_lines,
        ))
    }
}

fn numbered_preview(text: &str, max_lines: usize) -> String {
    let limit = max_lines.clamp(1, MAX_PREVIEW_LINES);
    let mut out = String::new();
    for (index, line) in text.lines().take(limit).enumerate() {
        let shown = if line.chars().count() > MAX_LINE_CHARS {
            line.chars().take(MAX_LINE_CHARS).collect::<String>() + "…"
        } else {
            line.to_string()
        };
        out.push_str(&format!("{}: {}\n", index + 1, shown));
    }
    let total = text.lines().count();
    if total > limit {
        out.push_str(&format!("… ({} more lines)\n", total - limit));
    }
    out
}
