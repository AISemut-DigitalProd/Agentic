use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ide::{compute_line_diff, safe_resolve};

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum FileEditOp {
    Create { path: String, content: String, #[serde(default)] overwrite: bool },
    Write { path: String, content: String },
    Replace { path: String, find: String, replace: String, #[serde(default)] replace_all: bool },
    Rename { from: String, to: String },
    Delete { path: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct MultiPatchFileSummary {
    pub path: String,
    pub action: String,
    pub added: usize,
    pub removed: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct MultiPatchResult {
    pub files_changed: usize,
    pub total_added: usize,
    pub total_removed: usize,
    pub files: Vec<MultiPatchFileSummary>,
    pub touched_paths: Vec<PathBuf>,
}

#[derive(Clone)]
struct StagedFile {
    full: PathBuf,
    original: Option<String>,
    next: Option<String>,
    action: String,
}

pub fn apply_multi_patch(workspace: &Path, ops: &[FileEditOp]) -> Result<MultiPatchResult, String> {
    if ops.is_empty() {
        return Err("Multi-patch requires at least one file operation.".into());
    }
    let mut staged: BTreeMap<String, StagedFile> = BTreeMap::new();
    for (idx, op) in ops.iter().enumerate() {
        stage_op(workspace, &mut staged, op).map_err(|e| format!("Op #{} failed (0 files written): {e}", idx + 1))?;
    }

    let mut backups: HashMap<PathBuf, Option<Vec<u8>>> = HashMap::new();
    for entry in staged.values() {
        let prev = if entry.full.exists() { Some(fs::read(&entry.full).map_err(|e| e.to_string())?) } else { None };
        backups.insert(entry.full.clone(), prev);
    }

    let mut written: Vec<PathBuf> = Vec::new();
    let commit_res: Result<(), String> = (|| {
        for entry in staged.values() {
            match &entry.next {
                Some(content) => {
                    if let Some(parent) = entry.full.parent() {
                        fs::create_dir_all(parent).map_err(|e| format!("mkdir failed: {e}"))?;
                    }
                    fs::write(&entry.full, content).map_err(|e| format!("write failed for {}: {e}", entry.full.display()))?;
                    written.push(entry.full.clone());
                }
                None if entry.full.exists() => {
                    fs::remove_file(&entry.full).map_err(|e| format!("delete failed for {}: {e}", entry.full.display()))?;
                    written.push(entry.full.clone());
                }
                None => {}
            }
        }
        Ok(())
    })();

    if let Err(err) = commit_res {
        for path in written.iter().rev() {
            if let Some(prev) = backups.get(path) {
                match prev {
                    Some(bytes) => { let _ = fs::write(path, bytes); }
                    None => { let _ = fs::remove_file(path); }
                }
            }
        }
        return Err(format!("Transactional commit aborted & rolled back: {err}"));
    }

    let (mut files, mut touched_paths, mut total_added, mut total_removed) = (Vec::new(), Vec::new(), 0, 0);
    for (rel, entry) in staged {
        let diff = compute_line_diff(entry.original.as_deref().unwrap_or(""), entry.next.as_deref().unwrap_or(""));
        total_added += diff.added;
        total_removed += diff.removed;
        touched_paths.push(entry.full);
        files.push(MultiPatchFileSummary { path: rel, action: entry.action, added: diff.added, removed: diff.removed });
    }
    Ok(MultiPatchResult { files_changed: files.len(), total_added, total_removed, files, touched_paths })
}

fn load_staged<'a>(
    workspace: &Path,
    staged: &'a mut BTreeMap<String, StagedFile>,
    rel: &str,
) -> Result<&'a mut StagedFile, String> {
    let key = rel.trim().trim_start_matches('/').to_string();
    let full = safe_resolve(workspace, &key)?;
    if !staged.contains_key(&key) {
        let original = if full.exists() {
            Some(fs::read_to_string(&full).map_err(|e| format!("Cannot read {key}: {e}"))?)
        } else {
            None
        };
        staged.insert(key.clone(), StagedFile { full, next: original.clone(), original, action: "edit".into() });
    }
    Ok(staged.get_mut(&key).unwrap())
}

fn stage_op(workspace: &Path, staged: &mut BTreeMap<String, StagedFile>, op: &FileEditOp) -> Result<(), String> {
    match op {
        FileEditOp::Create { path, content, overwrite } => {
            let entry = load_staged(workspace, staged, path)?;
            if entry.next.is_some() && !overwrite {
                return Err(format!("{path} already exists (set overwrite=true to replace)."));
            }
            entry.next = Some(content.clone());
            entry.action = "create".into();
        }
        FileEditOp::Write { path, content } => {
            let entry = load_staged(workspace, staged, path)?;
            entry.next = Some(content.clone());
            entry.action = if entry.original.is_some() { "write" } else { "create" }.into();
        }
        FileEditOp::Replace { path, find, replace, replace_all } => {
            if find.is_empty() { return Err(format!("find string cannot be empty for {path}.")); }
            let entry = load_staged(workspace, staged, path)?;
            let current = entry.next.as_ref().ok_or_else(|| format!("{path} does not exist."))?;
            let count = current.matches(find).count();
            if count == 0 { return Err(format!("Target text not found in {path}.")); }
            if count > 1 && !replace_all {
                return Err(format!("Target text appears {count} times in {path}; set replace_all=true or add context."));
            }
            entry.next = Some(if *replace_all { current.replace(find, replace) } else { current.replacen(find, replace, 1) });
            entry.action = "patch".into();
        }
        FileEditOp::Rename { from, to } => {
            let content = {
                let src = load_staged(workspace, staged, from)?;
                let body = src.next.take().ok_or_else(|| format!("Cannot rename missing file {from}."))?;
                src.action = "delete".into();
                body
            };
            let dst = load_staged(workspace, staged, to)?;
            if dst.next.is_some() { return Err(format!("Destination {to} already exists.")); }
            dst.next = Some(content);
            dst.action = "rename".into();
        }
        FileEditOp::Delete { path } => {
            let entry = load_staged(workspace, staged, path)?;
            if entry.next.is_none() { return Err(format!("Cannot delete missing file {path}.")); }
            entry.next = None;
            entry.action = "delete".into();
        }
    }
    Ok(())
}
