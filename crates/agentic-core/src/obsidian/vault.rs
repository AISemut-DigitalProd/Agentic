use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;

use super::parse::{collect_markdown_files, parse_frontmatter, redact_secrets, today_ymd};

pub const SHARED_DIR: &str = "Shared Memory & Knowledge";
pub const SHARED_MEMORIES_DIR: &str = "Shared Memory & Knowledge/Shared Memories";
pub const MCP_REGISTRY_JSON: &str = "Shared Memory & Knowledge/mcp-registry.json";
pub const SKILLS_REGISTRY_MD: &str = "Shared Memory & Knowledge/00 - Unified Skills Registry.md";
pub const MASTER_HUB_MD: &str = "00 - Master Agent Brain Hub.md";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ObsidianHit {
    pub title: String,
    pub path: String,
    pub snippet: String,
    pub agent: String,
    pub project: String,
}

pub fn resolve_vault_path(configured: &str) -> PathBuf {
    if !configured.trim().is_empty() {
        return PathBuf::from(configured.trim());
    }
    if let Ok(env_path) = std::env::var("OBSIDIAN_VAULT_PATH")
        && !env_path.trim().is_empty()
    {
        return PathBuf::from(env_path.trim());
    }
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join("Documents").join("Obsidian Vault")
}

pub fn safe_vault_file(vault: &Path, rel: &str) -> Result<PathBuf, String> {
    let clean = rel.trim().trim_start_matches('/');
    if clean.is_empty() {
        return Err("Note path is required.".into());
    }
    let candidate = Path::new(clean);
    if candidate.is_absolute()
        || candidate
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::RootDir | Component::Prefix(_)))
    {
        return Err("Path escapes Obsidian Vault.".into());
    }
    Ok(vault.join(candidate))
}

pub fn read_note(vault: &Path, rel: &str) -> Result<String, String> {
    let path = safe_vault_file(vault, rel)?;
    fs::read_to_string(&path).map_err(|e| format!("Could not read note '{rel}': {e}"))
}

pub fn write_note(vault: &Path, rel: &str, content: &str) -> Result<PathBuf, String> {
    let path = safe_vault_file(vault, rel)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&path, redact_secrets(content)).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn remember_to_vault(
    vault: &Path,
    title: &str,
    content: &str,
    project: &str,
    tags: &[String],
) -> Result<String, String> {
    let title = title.trim();
    if title.is_empty() || content.trim().is_empty() {
        return Err("Title and content are required.".into());
    }
    let date = today_ymd();
    let rel = format!("{SHARED_MEMORIES_DIR}/{date} - {}.md", sanitize_filename(title));
    let proj = if project.trim().is_empty() { "global" } else { project.trim() };
    let mut tag_list = vec!["mochiagent".to_string(), "shared-memory".to_string()];
    for t in tags {
        let clean = t.trim().trim_start_matches('#').to_lowercase();
        if !clean.is_empty() && !tag_list.contains(&clean) {
            tag_list.push(clean);
        }
    }
    let md = format!(
        "---\ntitle: \"{}\"\nagent: \"mochiagent\"\nproject: \"{}\"\ndate: \"{date}\"\ntags: [{}]\n---\n\n# {title}\n\n{}\n\nRelated: [[00 - Shared Memory Index]] · [[00 - Master Agent Brain Hub]]\n",
        title.replace('"', "'"),
        proj.replace('"', "'"),
        tag_list.join(", "),
        redact_secrets(content)
    );
    write_note(vault, &rel, &md)?;
    Ok(rel)
}

pub fn search_vault(vault: &Path, query: &str, limit: usize) -> Vec<ObsidianHit> {
    let needle = query.trim().to_ascii_lowercase();
    let mut files = collect_markdown_files(vault, 3);
    files.sort_by(|a, b| b.1.cmp(&a.1));
    let mut hits = Vec::new();
    for (path, _) in files {
        if hits.len() >= limit { break; }
        let Ok(text) = fs::read_to_string(&path) else { continue };
        let rel = path.strip_prefix(vault).unwrap_or(&path).to_string_lossy().replace('\\', "/");
        if !needle.is_empty() && !rel.to_ascii_lowercase().contains(&needle) && !text.to_ascii_lowercase().contains(&needle) {
            continue;
        }
        let (meta, body) = parse_frontmatter(&text);
        let title = meta
            .get("title")
            .cloned()
            .unwrap_or_else(|| path.file_stem().unwrap_or_default().to_string_lossy().into_owned());
        let snippet: String = body.lines().find(|l| !l.trim().is_empty()).unwrap_or("").chars().take(160).collect();
        hits.push(ObsidianHit {
            title,
            path: rel,
            snippet,
            agent: meta.get("agent").cloned().unwrap_or_default(),
            project: meta.get("project").cloned().unwrap_or_default(),
        });
    }
    hits
}

fn sanitize_filename(raw: &str) -> String {
    let s: String = raw
        .chars()
        .map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') { c } else { '-' })
        .collect();
    s.trim().chars().take(72).collect::<String>().trim().to_string()
}
