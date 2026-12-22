use std::fs;
use std::path::{Path, PathBuf};

use super::ImportCandidate;
use crate::skills::{NESTED_SKILL_FILE, is_safe_name};

pub const MAX_IMPORT_BYTES: u64 = 256 * 1024;
pub const IMPORT_SOURCES: [(&str, &str); 7] = [
    ("claude", ".claude/skills"),
    ("cursor", ".cursor/skills"),
    ("codex", ".codex/skills"),
    ("gemini", ".gemini/skills"),
    ("gemini", ".gemini/config/skills"),
    ("hermes", ".hermes/skills"),
    ("agents", ".agents/skills"),
];
const MARKDOWN_EXTENSION: &str = "md";

pub fn list_import_candidates(home: &Path) -> Vec<ImportCandidate> {
    let mut out: Vec<ImportCandidate> = IMPORT_SOURCES
        .iter()
        .flat_map(|(agent, relative)| scan_source(agent, &home.join(relative)))
        .collect();
    out.sort_by(|a, b| (&a.agent, &a.name).cmp(&(&b.agent, &b.name)));
    out.dedup_by(|a, b| a.agent == b.agent && a.name == b.name);
    out
}

fn scan_source(agent: &str, source: &Path) -> Vec<ImportCandidate> {
    let (Ok(root), Ok(items)) = (fs::canonicalize(source), fs::read_dir(source)) else {
        return Vec::new();
    };
    items
        .flatten()
        .filter_map(|item| candidate_at(agent, &root, &item.path()))
        .collect()
}

fn candidate_at(agent: &str, root: &Path, path: &Path) -> Option<ImportCandidate> {
    let (name, file) = skill_file(path)?;
    if !is_safe_name(&name) {
        return None;
    }
    let real = fs::canonicalize(&file).ok()?;
    if !real.starts_with(root) {
        return None;
    }
    let bytes = fs::metadata(&real).ok()?.len();
    if bytes > MAX_IMPORT_BYTES {
        return None;
    }
    Some(ImportCandidate {
        agent: agent.to_string(),
        name,
        path: real,
        bytes,
    })
}

fn skill_file(path: &Path) -> Option<(String, PathBuf)> {
    let is_markdown = path
        .extension()
        .is_some_and(|ext| ext == MARKDOWN_EXTENSION);
    if path.is_file() && is_markdown {
        return Some((path.file_stem()?.to_str()?.to_string(), path.to_path_buf()));
    }
    let nested = path.join(NESTED_SKILL_FILE);
    if path.is_dir() && nested.is_file() {
        return Some((path.file_name()?.to_str()?.to_string(), nested));
    }
    None
}
