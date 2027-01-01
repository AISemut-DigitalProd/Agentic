use std::fs;
use std::path::Path;
use std::process::Command;

use serde::Serialize;

use crate::ide::{detect_language, list_tree};

const MANIFEST_FILES: &[&str] = &["AGENTS.md", "CLAUDE.md", "Cargo.toml", "package.json", "pyproject.toml", "go.mod"];
const RUST_KEYS: &[&str] = &["pub fn ", "pub async fn ", "fn ", "async fn ", "pub struct ", "struct ", "pub enum ", "pub trait ", "impl "];
const JS_KEYS: &[&str] = &["export function ", "export async function ", "function ", "async function ", "export class ", "class ", "export interface ", "export type "];

#[derive(Debug, Clone, Serialize)]
pub struct FileSymbols {
    pub path: String,
    pub language: String,
    pub lines: usize,
    pub symbols: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RefHit {
    pub file: String,
    pub line: usize,
    pub snippet: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RepoMapReport {
    pub workspace: String,
    pub manifests: Vec<(String, String)>,
    pub files: Vec<FileSymbols>,
    pub references: Vec<RefHit>,
    pub total_files_scanned: usize,
}

pub fn build_repo_map(
    workspace: &Path,
    query: Option<&str>,
    max_files: usize,
    max_symbols_per_file: usize,
) -> RepoMapReport {
    let manifests = load_manifests(workspace);
    let tree = list_tree(workspace, max_files.clamp(10, 400));
    let (mut files, sym_cap, mut scanned) = (Vec::new(), max_symbols_per_file.clamp(2, 24), 0usize);

    for node in &tree {
        if node.is_dir { continue; }
        scanned += 1;
        let lang = detect_language(&node.path);
        if lang == "text" || lang == "json" { continue; }
        let full = workspace.join(&node.path);
        if fs::metadata(&full).map_or(true, |m| m.len() > 256 * 1024) { continue; }
        let Ok(content) = fs::read_to_string(&full) else { continue };
        let symbols = extract_symbols(&lang, &content, sym_cap);
        if !symbols.is_empty() {
            files.push(FileSymbols { path: node.path.clone(), language: lang, lines: content.lines().count(), symbols });
        }
        if files.len() >= max_files.clamp(10, 120) { break; }
    }

    let references = query
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .map(|q| search_references(workspace, q, 30))
        .unwrap_or_default();

    RepoMapReport {
        workspace: workspace.to_string_lossy().into_owned(),
        manifests,
        files,
        references,
        total_files_scanned: scanned,
    }
}

fn load_manifests(workspace: &Path) -> Vec<(String, String)> {
    MANIFEST_FILES
        .iter()
        .filter_map(|name| {
            let raw = fs::read_to_string(workspace.join(name)).ok()?;
            Some(((*name).to_string(), raw.chars().take(1200).collect()))
        })
        .collect()
}

fn extract_symbols(lang: &str, content: &str, cap: usize) -> Vec<String> {
    let mut out = Vec::new();
    for (idx, raw) in content.lines().enumerate() {
        let line = raw.trim();
        let matched = match lang {
            "rust" => RUST_KEYS.iter().any(|k| line.starts_with(k)),
            "javascript" | "typescript" => JS_KEYS.iter().any(|k| line.starts_with(k)),
            "python" => line.starts_with("def ") || line.starts_with("async def ") || line.starts_with("class "),
            "go" => line.starts_with("func ") || line.starts_with("type "),
            _ => false,
        };
        if matched {
            let sig: String = line.chars().take(96).collect();
            out.push(format!("L{}: {sig}", idx + 1));
            if out.len() >= cap { break; }
        }
    }
    out
}

pub fn search_references(workspace: &Path, query: &str, limit: usize) -> Vec<RefHit> {
    let rg_out = Command::new("rg")
        .args(["--line-number", "--no-heading", "--color=never", "--max-count", "5", "--glob", "!.git", "--glob", "!target", "--glob", "!node_modules", "--fixed-strings", query])
        .current_dir(workspace)
        .output();
    if let Ok(out) = rg_out {
        let mut hits = Vec::new();
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let mut parts = line.splitn(3, ':');
            if let (Some(f), Some(ln), Some(snip)) = (parts.next(), parts.next(), parts.next()) {
                hits.push(RefHit { file: f.to_string(), line: ln.parse().unwrap_or(1), snippet: snip.trim().chars().take(120).collect() });
                if hits.len() >= limit { break; }
            }
        }
        return hits;
    }
    fallback_search(workspace, query, limit)
}

fn fallback_search(workspace: &Path, query: &str, limit: usize) -> Vec<RefHit> {
    let mut hits = Vec::new();
    for node in list_tree(workspace, 250) {
        if node.is_dir { continue; }
        let Ok(raw) = fs::read_to_string(workspace.join(&node.path)) else { continue };
        for (i, line) in raw.lines().enumerate() {
            if line.contains(query) {
                hits.push(RefHit { file: node.path.clone(), line: i + 1, snippet: line.trim().chars().take(120).collect() });
                if hits.len() >= limit { return hits; }
            }
        }
    }
    hits
}

pub fn format_repo_map(report: &RepoMapReport) -> String {
    let mut lines = vec![format!(
        "Repo Map ({}, {} files scanned, {} indexed):",
        report.workspace, report.total_files_scanned, report.files.len()
    )];
    if !report.manifests.is_empty() {
        let names: Vec<&str> = report.manifests.iter().map(|(k, _)| k.as_str()).collect();
        lines.push(format!("Manifests: {}", names.join(", ")));
    }
    for f in &report.files {
        lines.push(format!("\n[{}] ({}, {} lines)", f.path, f.language, f.lines));
        for sym in &f.symbols { lines.push(format!("  {sym}")); }
    }
    if !report.references.is_empty() {
        lines.push("\nReferences:".into());
        for r in &report.references { lines.push(format!("  {}:{}  {}", r.file, r.line, r.snippet)); }
    }
    lines.join("\n")
}
