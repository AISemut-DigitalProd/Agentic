use std::fs;
use std::path::{Path, PathBuf};

use super::catalog::CatalogSkill;
use super::parse::parse_frontmatter;

pub fn default_hermes_skills_dir() -> PathBuf {
    if let Ok(home) = std::env::var("HERMES_HOME") && !home.trim().is_empty() {
        let p = PathBuf::from(home).join("skills");
        if p.is_dir() {
            return p;
        }
    }
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join(".hermes").join("skills")
}

pub fn scan_hermes_ops_skills(root: &Path) -> Vec<CatalogSkill> {
    let mut out = Vec::new();
    if !root.is_dir() {
        return out;
    }
    walk_hermes_dir(root, root, 0, &mut out);
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

fn walk_hermes_dir(root: &Path, dir: &Path, depth: usize, out: &mut Vec<CatalogSkill>) {
    if depth > 4 || out.len() >= 250 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink()) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "references" || name == "scripts" || name == "templates" {
            continue;
        }
        if path.is_dir() {
            let skill_file = path.join("SKILL.md");
            if skill_file.is_file() {
                if let Some(skill) = parse_skill_file(root, &path, &skill_file) {
                    out.push(skill);
                }
            } else {
                walk_hermes_dir(root, &path, depth + 1, out);
            }
        }
    }
}

fn parse_skill_file(root: &Path, dir: &Path, skill_file: &Path) -> Option<CatalogSkill> {
    let raw = fs::read_to_string(skill_file).ok()?;
    let (meta, body) = parse_frontmatter(&raw);
    let folder = dir.file_name()?.to_string_lossy().into_owned();
    let name = meta.get("name").cloned().filter(|s| !s.is_empty()).unwrap_or(folder);
    let desc = meta
        .get("description")
        .cloned()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            body.lines()
                .map(str::trim)
                .find(|l| !l.is_empty() && !l.starts_with('#'))
                .unwrap_or("Hermes operational skill")
                .chars()
                .take(140)
                .collect()
        });
    let rel_group = dir
        .strip_prefix(root)
        .ok()
        .and_then(|r| r.components().next())
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .unwrap_or_else(|| "ops".into());
    Some(CatalogSkill {
        name,
        description: format!("[Hermes/{rel_group}] {desc}"),
        path: skill_file.to_string_lossy().into_owned(),
        category: "Hermes Ops".into(),
        source: "hermes-ops".into(),
    })
}
