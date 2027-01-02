use std::collections::HashSet;
use std::fs;
use std::path::Path;

use serde::Serialize;

use super::hermes_skills::{default_hermes_skills_dir, scan_hermes_ops_skills};
use super::vault::{MCP_REGISTRY_JSON, SKILLS_REGISTRY_MD};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogSkill {
    pub name: String,
    pub description: String,
    pub path: String,
    pub category: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogMcp {
    pub name: String,
    pub description: String,
    pub command: String,
    pub args: Vec<String>,
    pub url: String,
    pub sources: Vec<String>,
    pub category: String,
}

pub fn parse_unified_skills(vault: &Path) -> Vec<CatalogSkill> {
    let mut out = scan_hermes_ops_skills(&default_hermes_skills_dir());
    let mut seen: HashSet<String> = out.iter().map(|s| s.name.to_ascii_lowercase()).collect();
    let Ok(raw) = fs::read_to_string(vault.join(SKILLS_REGISTRY_MD)) else {
        return out;
    };
    for line in raw.lines() {
        if !line.starts_with('|') {
            continue;
        }
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        if cols.len() < 4 {
            continue;
        }
        let name = cols[1].trim_matches(['*', '`', ' ']);
        if name.is_empty() || name.eq_ignore_ascii_case("nama skill") || name.starts_with(':') {
            continue;
        }
        if !seen.insert(name.to_ascii_lowercase()) {
            continue;
        }
        let desc = cols[2].trim().to_string();
        let path = cols[3].trim_matches(['`', ' ']).to_string();
        out.push(CatalogSkill {
            category: classify_skill(name, &desc).to_string(),
            name: name.to_string(),
            description: desc,
            path,
            source: "obsidian-hub".to_string(),
        });
    }
    out
}

pub fn parse_unified_mcps(vault: &Path) -> Vec<CatalogMcp> {
    let mut out = Vec::new();
    if let Ok(raw) = fs::read_to_string(vault.join(MCP_REGISTRY_JSON))
        && let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw)
        && let Some(map) = val["mcpServers"].as_object()
    {
        for (name, cfg) in map {
            let command = cfg["command"].as_str().unwrap_or_default().to_string();
            let args: Vec<String> = cfg["args"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect();
            let url = cfg["serverUrl"]
                .as_str()
                .or_else(|| cfg["url"].as_str())
                .unwrap_or_default()
                .to_string();
            let sources: Vec<String> = cfg["sources"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect();
            let desc = if !url.is_empty() {
                format!("Synced remote MCP server ({})", sources.join(", "))
            } else {
                format!("Synced local stdio MCP ({command})")
            };
            out.push(CatalogMcp {
                name: name.clone(),
                description: desc,
                command,
                args,
                url,
                sources,
                category: "Obsidian Synced".to_string(),
            });
        }
    }
    for (name, desc, cmd, args, url, cat) in builtin_mcp_templates() {
        if !out.iter().any(|m| m.name == name) {
            out.push(CatalogMcp {
                name: name.into(),
                description: desc.into(),
                command: cmd.into(),
                args: args.iter().map(|s| (*s).into()).collect(),
                url: url.into(),
                sources: vec!["featured".into()],
                category: cat.into(),
            });
        }
    }
    out
}

fn builtin_mcp_templates() -> [(&'static str, &'static str, &'static str, &'static [&'static str], &'static str, &'static str); 6] {
    [
        ("filesystem", "Read, write, and search local directories via official MCP Filesystem server.", "npx", &["-y", "@modelcontextprotocol/server-filesystem", "."], "", "Developer"),
        ("playwright", "Headless browser automation and accessibility snapshot testing via Playwright MCP.", "npx", &["-y", "@playwright/mcp@latest"], "", "Browser"),
        ("fetch", "Clean web page fetching and Markdown conversion via MCP Fetch.", "uvx", &["mcp-server-fetch"], "", "Web"),
        ("sqlite", "Query and inspect local SQLite databases safely via MCP.", "uvx", &["mcp-server-sqlite"], "", "Data"),
        ("github", "Inspect issues, PRs, branches, and repositories via GitHub MCP.", "npx", &["-y", "@modelcontextprotocol/server-github"], "", "Developer"),
        ("remotion", "Official Remotion Streamable HTTP MCP server for React/TypeScript video scaffolding, docs, and project workflows.", "", &[], "https://remotion.dev/mcp", "Motion & Video"),
    ]
}

fn classify_skill(name: &str, desc: &str) -> &'static str {
    let hay = format!("{name} {desc}").to_ascii_lowercase();
    if ["animasi", "video", "remotion", "threejs", "3d", "blender", "voxel", "manim", "hyperframes"].iter().any(|k| hay.contains(k)) {
        "Video & 3D"
    } else if ["design", "ui", "ux", "css", "tailwind", "figma", "canva", "theme", "a11y", "svg"].iter().any(|k| hay.contains(k)) {
        "Design & UI"
    } else if ["paper", "arxiv", "research", "scholar", "academic", "citation", "turnitin", "bibliometric"].iter().any(|k| hay.contains(k)) {
        "Research"
    } else if ["sql", "excel", "xlsx", "dcf", "stock", "crypto", "indodax", "idx", "finance", "bigquery"].iter().any(|k| hay.contains(k)) {
        "Data & Finance"
    } else if ["rust", "python", "react", "typescript", "debug", "test", "git", "docker", "api", "mcp", "security", "code"].iter().any(|k| hay.contains(k)) {
        "Coding"
    } else if ["cron", "schedule", "email", "telegram", "browser", "scrape", "obsidian", "hermes", "automation"].iter().any(|k| hay.contains(k)) {
        "Automation"
    } else {
        "General"
    }
}
