use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use agentic_core::settings::AppPaths;
use agentic_core::skills::SkillLibrary;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const MCP_REGISTRY_URL: &str = "https://registry.modelcontextprotocol.io/v0/servers?limit=100";
const OPENAI_SKILLS_API: &str = "https://api.github.com/repos/openai/skills/contents/skills/.curated";
const OPENAI_RAW_BASE: &str = "https://raw.githubusercontent.com/openai/skills/main/";
const ONLINE_CACHE_FILE: &str = "online_catalog_cache.json";
const MAX_SKILL_BYTES: usize = 256 * 1024;
const HTTP_TIMEOUT_SECS: u64 = 12;
const CODEX_RUNTIME_LOCKED: &[&str] = &[
    "codex-app-tools",
    "unified-computer-use",
    "browser",
    "computer-use",
];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginCatalogItem {
    pub id: String,
    pub name: String,
    pub display_name: String,
    pub source: String,
    pub author: String,
    pub version: String,
    pub description: String,
    pub license: String,
    pub category: String,
    pub homepage: String,
    pub repo_url: String,
    pub raw_skill_url: String,
    pub remote_mcp_url: String,
    pub mcp_command: String,
    pub mcp_args: Vec<String>,
    pub local_path: String,
    pub skill_count: usize,
    pub mcp_count: usize,
    pub keywords: Vec<String>,
    pub installed: bool,
    pub compat: String,
    pub needs_auth: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct OnlineCache {
    #[serde(default)]
    updated_at: u64,
    #[serde(default)]
    mcp_servers: Vec<PluginCatalogItem>,
    #[serde(default)]
    codex_extra_names: Vec<String>,
}

fn home_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}

fn cache_path(paths: &AppPaths) -> PathBuf {
    paths.config_dir.join(ONLINE_CACHE_FILE)
}

fn load_online_cache(paths: &AppPaths) -> OnlineCache {
    fs::read_to_string(cache_path(paths))
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_online_cache(paths: &AppPaths, cache: &OnlineCache) -> Result<(), String> {
    if let Some(parent) = cache_path(paths).parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_string_pretty(cache).map_err(|e| e.to_string())?;
    fs::write(cache_path(paths), body).map_err(|e| e.to_string())
}

fn is_https_or_http(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

fn extract_str(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or_default().trim().to_string()
}

fn author_text(v: &Value) -> String {
    if let Some(s) = v.as_str() {
        return s.trim().to_string();
    }
    v["name"].as_str().unwrap_or_default().trim().to_string()
}

fn count_skills(dir: &Path) -> usize {
    let skills_dir = dir.join("skills");
    if !skills_dir.is_dir() {
        return usize::from(dir.join("SKILL.md").is_file());
    }
    fs::read_dir(skills_dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("SKILL.md").is_file())
        .count()
}

fn scan_mcp_meta(dir: &Path) -> (usize, String, String, Vec<String>, bool) {
    let mut count = 0usize;
    let mut remote_url = String::new();
    let mut cmd = String::new();
    let mut args = Vec::new();
    let mut needs_auth = false;
    let mut seen = HashSet::new();
    for file in ["mcp.json", "mcp_config.json", ".mcp.json"] {
        let path = dir.join(file);
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(val) = serde_json::from_str::<Value>(&raw) else {
            continue;
        };
        let map = val["mcpServers"].as_object().or_else(|| val.as_object());
        let Some(servers) = map else { continue };
        for (name, cfg) in servers {
            if !cfg.is_object() || !seen.insert(name.to_ascii_lowercase()) {
                continue;
            }
            count += 1;
            if cfg.get("headers").is_some()
                || cfg.get("env").is_some()
                || cfg.get("oauth").is_some()
                || cfg.get("auth").is_some()
            {
                needs_auth = true;
            }
            let u = cfg["url"]
                .as_str()
                .or_else(|| cfg["serverUrl"].as_str())
                .or_else(|| cfg["httpUrl"].as_str())
                .unwrap_or_default()
                .trim();
            if remote_url.is_empty() && !u.is_empty() && is_https_or_http(u) {
                remote_url = u.to_string();
            }
            if cmd.is_empty() {
                let c = cfg["command"].as_str().unwrap_or_default().trim();
                if !c.is_empty() && !c.contains("ChatGPT.app") && !c.contains(".codex/") {
                    cmd = c.to_string();
                    args = cfg["args"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect();
                }
            }
        }
    }
    (count, remote_url, cmd, args, needs_auth)
}

fn titleize(slug: &str) -> String {
    slug.split(['-', '_'])
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut chars = p.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn infer_category(name: &str, desc: &str, keywords: &[String]) -> String {
    let hay = format!("{name} {desc} {}", keywords.join(" ")).to_ascii_lowercase();
    if ["bigquery", "sql", "data", "analytics", "database", "postgres", "supabase", "spark", "dbt"]
        .iter()
        .any(|k| hay.contains(k))
    {
        "Data & Cloud".into()
    } else if ["figma", "canva", "design", "ui", "slide", "video", "image", "audio", "3d", "creative"]
        .iter()
        .any(|k| hay.contains(k))
    {
        "Design & Media".into()
    } else if ["github", "git", "code", "dev", "api", "rust", "python", "deploy", "cloudflare", "vercel", "test"]
        .iter()
        .any(|k| hay.contains(k))
    {
        "Developer Tools".into()
    } else if ["gmail", "calendar", "docs", "sheets", "drive", "notion", "linear", "slack", "stripe", "zapier", "n8n"]
        .iter()
        .any(|k| hay.contains(k))
    {
        "Productivity".into()
    } else {
        "General".into()
    }
}

fn scan_local_antigravity(home: &Path, items: &mut BTreeMap<String, PluginCatalogItem>) {
    let root = home.join(".gemini/config/plugins");
    let Ok(entries) = fs::read_dir(&root) else {
        return;
    };
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() || fs::symlink_metadata(&dir).is_ok_and(|m| m.file_type().is_symlink()) {
            continue;
        }
        let slug = entry.file_name().to_string_lossy().into_owned();
        if slug.starts_with('.') {
            continue;
        }
        let manifest: Value = fs::read_to_string(dir.join("plugin.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let skill_count = count_skills(&dir);
        let (mcp_count, remote_mcp_url, mcp_command, mcp_args, needs_auth) = scan_mcp_meta(&dir);
        let display_name = {
            let d = extract_str(&manifest, "displayName");
            if d.is_empty() { titleize(&slug) } else { d }
        };
        let description = extract_str(&manifest, "description");
        let license = extract_str(&manifest, "license");
        let keywords: Vec<String> = manifest["keywords"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|k| k.as_str().map(str::to_string))
            .take(6)
            .collect();
        let compat = if skill_count > 0 || !remote_mcp_url.is_empty() || !mcp_command.is_empty() {
            if needs_auth { "needs-auth" } else { "compatible" }
        } else {
            "external"
        };
        let key = format!("antigravity:{slug}");
        items.insert(
            key.clone(),
            PluginCatalogItem {
                id: key,
                name: slug.clone(),
                display_name,
                source: "antigravity".into(),
                author: {
                    let a = author_text(&manifest["author"]);
                    if a.is_empty() { "Antigravity".into() } else { a }
                },
                version: extract_str(&manifest, "version"),
                description: if description.is_empty() {
                    format!("Installed Antigravity plugin ({skill_count} skills, {mcp_count} MCP).")
                } else {
                    description
                },
                license,
                category: infer_category(&slug, &extract_str(&manifest, "description"), &keywords),
                homepage: extract_str(&manifest, "homepage"),
                repo_url: extract_str(&manifest, "repository"),
                raw_skill_url: String::new(),
                remote_mcp_url,
                mcp_command,
                mcp_args,
                local_path: dir.to_string_lossy().into_owned(),
                skill_count,
                mcp_count,
                keywords,
                installed: true,
                compat: compat.into(),
                needs_auth,
            },
        );
    }
}

fn scan_antigravity_marketplaces(home: &Path, items: &mut BTreeMap<String, PluginCatalogItem>) {
    let mp_root = home.join(".gemini/antigravity/cache/marketplaces");
    for channel in ["antigravity-plugins-official", "antigravity-plugins-partners"] {
        let path = mp_root.join(channel).join("marketplace.json");
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(val) = serde_json::from_str::<Value>(&raw) else {
            continue;
        };
        let Some(arr) = val["plugins"].as_array() else {
            continue;
        };
        for p in arr {
            let slug = extract_str(p, "name");
            if slug.is_empty() {
                continue;
            }
            let key = format!("antigravity:{slug}");
            let repo_url = extract_str(p, "repository");
            let homepage = extract_str(p, "homepage");
            let license = extract_str(p, "license");
            let desc = extract_str(p, "description");
            let display_name = {
                let d = extract_str(p, "displayName");
                if d.is_empty() { titleize(&slug) } else { d }
            };
            let keywords: Vec<String> = p["keywords"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|k| k.as_str().map(str::to_string))
                .take(6)
                .collect();
            let author = {
                let a = author_text(&p["author"]);
                if !a.is_empty() {
                    a
                } else if channel.contains("official") {
                    "Google Official".into()
                } else {
                    "Partner".into()
                }
            };
            let category = {
                let c = extract_str(p, "category");
                if c.is_empty() { infer_category(&slug, &desc, &keywords) } else { c }
            };
            if let Some(existing) = items.get_mut(&key) {
                if existing.homepage.is_empty() {
                    existing.homepage = homepage;
                }
                if existing.repo_url.is_empty() {
                    existing.repo_url = repo_url;
                }
                if existing.license.is_empty() {
                    existing.license = license;
                }
                if existing.description.starts_with("Installed Antigravity plugin") && !desc.is_empty() {
                    existing.description = desc;
                }
                if existing.keywords.is_empty() {
                    existing.keywords = keywords;
                }
                if existing.version.is_empty() {
                    existing.version = extract_str(p, "version");
                }
                continue;
            }
            let is_prop = license.eq_ignore_ascii_case("proprietary");
            let is_oss = !is_prop && repo_url.starts_with("https://github.com/");
            items.insert(
                key.clone(),
                PluginCatalogItem {
                    id: key,
                    name: slug,
                    display_name,
                    source: "antigravity".into(),
                    author,
                    version: extract_str(p, "version"),
                    description: desc,
                    license,
                    category,
                    homepage,
                    repo_url,
                    raw_skill_url: String::new(),
                    remote_mcp_url: String::new(),
                    mcp_command: String::new(),
                    mcp_args: Vec::new(),
                    local_path: String::new(),
                    skill_count: 0,
                    mcp_count: 0,
                    keywords,
                    installed: false,
                    compat: if is_oss { "open-source" } else { "external" }.into(),
                    needs_auth: false,
                },
            );
        }
    }
}

fn scan_local_codex(home: &Path, items: &mut BTreeMap<String, PluginCatalogItem>) {
    let base = home.join(".codex/plugins/cache");
    for group in ["openai-curated-remote", "openai-primary-runtime", "openai-bundled"] {
        let dir = base.join(group);
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let pdir = entry.path();
            if !pdir.is_dir() {
                continue;
            }
            let slug = entry.file_name().to_string_lossy().into_owned();
            if slug.starts_with('.') {
                continue;
            }
            let mut vers: Vec<PathBuf> = fs::read_dir(&pdir)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir() && !p.file_name().unwrap_or_default().to_string_lossy().starts_with('.'))
                .collect();
            vers.sort();
            let Some(latest) = vers.pop() else { continue };
            let version = latest
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            let manifest: Value = fs::read_to_string(latest.join(".codex-plugin/plugin.json"))
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default();
            let skill_count = count_skills(&latest);
            let (mcp_count, _, _, _, needs_auth) = scan_mcp_meta(&latest);
            let runtime_locked = CODEX_RUNTIME_LOCKED.contains(&slug.as_str());
            let compat = if runtime_locked {
                "runtime-only"
            } else if skill_count > 0 {
                "compatible"
            } else {
                "external"
            };
            let desc = extract_str(&manifest, "description");
            let key = format!("codex:{slug}");
            items.insert(
                key.clone(),
                PluginCatalogItem {
                    id: key,
                    name: slug.clone(),
                    display_name: {
                        let d = extract_str(&manifest, "displayName");
                        if d.is_empty() { titleize(&slug) } else { d }
                    },
                    source: "codex".into(),
                    author: "OpenAI Codex".into(),
                    version,
                    description: if desc.is_empty() {
                        if runtime_locked {
                            "Bound to internal Codex/ChatGPT desktop runtime.".into()
                        } else {
                            format!("Installed Codex plugin ({skill_count} skills).")
                        }
                    } else {
                        desc.clone()
                    },
                    license: "Codex Local".into(),
                    category: infer_category(&slug, &desc, &[]),
                    homepage: String::new(),
                    repo_url: String::new(),
                    raw_skill_url: String::new(),
                    remote_mcp_url: String::new(),
                    mcp_command: String::new(),
                    mcp_args: Vec::new(),
                    local_path: latest.to_string_lossy().into_owned(),
                    skill_count,
                    mcp_count,
                    keywords: vec![group.replace("openai-", "")],
                    installed: true,
                    compat: compat.into(),
                    needs_auth,
                },
            );
        }
    }
}

fn scan_codex_curated_cache(
    home: &Path,
    installed_skills: &HashSet<String>,
    extra_names: &[String],
    items: &mut BTreeMap<String, PluginCatalogItem>,
) {
    let mut seen_names = HashSet::new();
    let cache = home.join(".codex/vendor_imports/skills-curated-cache.json");
    if let Ok(raw) = fs::read_to_string(&cache)
        && let Ok(val) = serde_json::from_str::<Value>(&raw)
        && let Some(arr) = val["skills"].as_array()
    {
        for s in arr {
            let slug = extract_str(s, "id");
            if slug.is_empty() {
                continue;
            }
            seen_names.insert(slug.to_ascii_lowercase());
            let repo_path = extract_str(s, "repoPath");
            let desc = {
                let d = extract_str(s, "shortDescription");
                if d.is_empty() { extract_str(s, "description") } else { d }
            };
            let key = format!("codex-skill:{slug}");
            let is_installed = installed_skills.contains(&slug.to_ascii_lowercase());
            items.insert(
                key.clone(),
                PluginCatalogItem {
                    id: key,
                    name: slug.clone(),
                    display_name: titleize(&slug),
                    source: "codex".into(),
                    author: "openai/skills".into(),
                    version: "curated".into(),
                    description: desc,
                    license: "Apache-2.0".into(),
                    category: infer_category(&slug, &extract_str(s, "description"), &[]),
                    homepage: "https://github.com/openai/skills".into(),
                    repo_url: format!("https://github.com/openai/skills/tree/main/{repo_path}"),
                    raw_skill_url: format!("{OPENAI_RAW_BASE}{repo_path}/SKILL.md"),
                    remote_mcp_url: String::new(),
                    mcp_command: String::new(),
                    mcp_args: Vec::new(),
                    local_path: String::new(),
                    skill_count: 1,
                    mcp_count: 0,
                    keywords: vec!["skill".into(), "curated".into()],
                    installed: is_installed,
                    compat: "open-source".into(),
                    needs_auth: false,
                },
            );
        }
    }
    for slug in extra_names {
        if slug.trim().is_empty() || !seen_names.insert(slug.to_ascii_lowercase()) {
            continue;
        }
        let key = format!("codex-skill:{slug}");
        items.insert(
            key.clone(),
            PluginCatalogItem {
                id: key,
                name: slug.clone(),
                display_name: titleize(slug),
                source: "codex".into(),
                author: "openai/skills".into(),
                version: "curated".into(),
                description: format!("Curated skill '{slug}' from openai/skills."),
                license: "Apache-2.0".into(),
                category: infer_category(slug, "", &[]),
                homepage: "https://github.com/openai/skills".into(),
                repo_url: format!("https://github.com/openai/skills/tree/main/skills/.curated/{slug}"),
                raw_skill_url: format!("{OPENAI_RAW_BASE}skills/.curated/{slug}/SKILL.md"),
                remote_mcp_url: String::new(),
                mcp_command: String::new(),
                mcp_args: Vec::new(),
                local_path: String::new(),
                skill_count: 1,
                mcp_count: 0,
                keywords: vec!["skill".into(), "online".into()],
                installed: installed_skills.contains(&slug.to_ascii_lowercase()),
                compat: "open-source".into(),
                needs_auth: false,
            },
        );
    }
}

pub fn collect_plugins_catalog(
    paths: &AppPaths,
    installed_skill_names: &HashSet<String>,
) -> (Vec<PluginCatalogItem>, u64) {
    let home = home_dir();
    let online = load_online_cache(paths);
    let mut map: BTreeMap<String, PluginCatalogItem> = BTreeMap::new();
    scan_local_antigravity(&home, &mut map);
    scan_antigravity_marketplaces(&home, &mut map);
    scan_local_codex(&home, &mut map);
    scan_codex_curated_cache(&home, installed_skill_names, &online.codex_extra_names, &mut map);
    add_featured_motion_plugins(&mut map);
    for mut m in online.mcp_servers {
        map.insert(m.id.clone(), {
            m.installed = false;
            m
        });
    }
    let mut list: Vec<PluginCatalogItem> = map.into_values().collect();
    list.sort_by(|a, b| {
        b.installed
            .cmp(&a.installed)
            .then_with(|| a.source.cmp(&b.source))
            .then_with(|| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()))
    });
    (list, online.updated_at)
}

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(HTTP_TIMEOUT_SECS))
        .user_agent("MochiAgent/0.1.1")
        .build()
        .map_err(|e| e.to_string())
}

pub fn sync_online_catalog(paths: &AppPaths) -> Result<String, String> {
    let client = http_client()?;
    let (mcp_servers, codex_extra_names) = tauri::async_runtime::block_on(async move {
        let mut servers_map: HashMap<String, PluginCatalogItem> = HashMap::new();
        let mcp_res = client.get(MCP_REGISTRY_URL).send().await;
        if let Ok(resp) = mcp_res
            && resp.status().is_success()
            && let Ok(bytes) = resp.bytes().await
            && let Ok(val) = serde_json::from_slice::<Value>(&bytes)
            && let Some(arr) = val["servers"].as_array()
        {
            for item in arr {
                let s = &item["server"];
                let raw_name = extract_str(s, "name");
                if raw_name.is_empty() {
                    continue;
                }
                let short_name = raw_name.split('/').next_back().unwrap_or(&raw_name).to_string();
                let title = {
                    let t = extract_str(s, "title");
                    if t.is_empty() { titleize(&short_name) } else { t }
                };
                let desc = extract_str(s, "description");
                let website = extract_str(s, "websiteUrl");
                let repo_url = extract_str(&s["repository"], "url");
                let remote_url = s["remotes"]
                    .as_array()
                    .and_then(|r| {
                        r.iter().find_map(|x| {
                            let u = x["url"].as_str().unwrap_or_default().trim();
                            is_https_or_http(u).then(|| u.to_string())
                        })
                    })
                    .unwrap_or_default();
                let (mcp_cmd, mcp_args) = s["packages"]
                    .as_array()
                    .and_then(|p| p.first())
                    .map(|pkg| {
                        let reg = extract_str(pkg, "registryType");
                        let ident = extract_str(pkg, "identifier");
                        if ident.is_empty() {
                            (String::new(), Vec::new())
                        } else if reg == "pypi" {
                            ("uvx".into(), vec![ident])
                        } else if reg == "npm" {
                            ("npx".into(), vec!["-y".into(), ident])
                        } else {
                            (String::new(), Vec::new())
                        }
                    })
                    .unwrap_or_default();
                let compat = if !remote_url.is_empty() || !mcp_cmd.is_empty() {
                    "compatible"
                } else {
                    "external"
                };
                let key = format!("mcp-registry:{raw_name}");
                servers_map.insert(
                    key.clone(),
                    PluginCatalogItem {
                        id: key,
                        name: short_name.clone(),
                        display_name: title,
                        source: "mcp-registry".into(),
                        author: raw_name.split('/').next().unwrap_or("MCP Registry").to_string(),
                        version: extract_str(s, "version"),
                        description: desc.clone(),
                        license: "MCP Registry".into(),
                        category: infer_category(&short_name, &desc, &[]),
                        homepage: website,
                        repo_url,
                        raw_skill_url: String::new(),
                        remote_mcp_url: remote_url,
                        mcp_command: mcp_cmd,
                        mcp_args,
                        local_path: String::new(),
                        skill_count: 0,
                        mcp_count: 1,
                        keywords: vec!["mcp".into(), "official".into()],
                        installed: false,
                        compat: compat.into(),
                        needs_auth: false,
                    },
                );
            }
        }
        let mut extra = Vec::new();
        if let Ok(resp) = client.get(OPENAI_SKILLS_API).send().await
            && resp.status().is_success()
            && let Ok(bytes) = resp.bytes().await
            && let Ok(Value::Array(arr)) = serde_json::from_slice::<Value>(&bytes)
        {
            for entry in arr {
                if entry["type"].as_str() == Some("dir") {
                    let name = extract_str(&entry, "name");
                    if !name.is_empty() {
                        extra.push(name);
                    }
                }
            }
        }
        let mut list: Vec<PluginCatalogItem> = servers_map.into_values().collect();
        list.sort_by(|a, b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));
        (list, extra)
    });

    if mcp_servers.is_empty() && codex_extra_names.is_empty() {
        return Err("Online sync returned no entries (network offline or rate-limited). Local catalog remains available.".into());
    }
    let now = agentic_core::checkpoint::unix_seconds();
    let existing = load_online_cache(paths);
    let cache = OnlineCache {
        updated_at: now,
        mcp_servers: if mcp_servers.is_empty() { existing.mcp_servers } else { mcp_servers },
        codex_extra_names: if codex_extra_names.is_empty() { existing.codex_extra_names } else { codex_extra_names },
    };
    save_online_cache(paths, &cache)?;
    Ok(format!(
        "Synced {} MCP Registry server(s) and {} online Codex skill link(s).",
        cache.mcp_servers.len(),
        cache.codex_extra_names.len()
    ))
}

fn is_allowed_plugin_root(path: &Path) -> bool {
    let home = home_dir();
    let roots = [
        home.join(".gemini/config/plugins"),
        home.join(".codex/plugins/cache"),
    ];
    let Ok(canon) = path.canonicalize() else {
        return false;
    };
    roots
        .iter()
        .filter_map(|r| r.canonicalize().ok())
        .any(|r| canon.starts_with(r))
}

fn fetch_raw_markdown(url: &str) -> Result<String, String> {
    if !url.starts_with("https://raw.githubusercontent.com/") {
        return Err("Only HTTPS raw.githubusercontent.com SKILL.md URLs are allowed.".into());
    }
    let client = http_client()?;
    tauri::async_runtime::block_on(async move {
        let resp = client.get(url).send().await.map_err(|e| e.to_string())?;
        if !resp.status().is_success() {
            return Err(format!("HTTP {} while fetching SKILL.md", resp.status()));
        }
        let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
        if bytes.len() > MAX_SKILL_BYTES {
            return Err("Remote SKILL.md exceeds 256 KiB safety limit.".into());
        }
        String::from_utf8(bytes.to_vec()).map_err(|e| e.to_string())
    })
}

pub fn install_plugin_skills(
    paths: &AppPaths,
    payload: &Value,
) -> Result<String, String> {
    let name = extract_str(payload, "name");
    let local_path = extract_str(payload, "localPath");
    let raw_skill_url = extract_str(payload, "rawSkillUrl");
    let repo_url = extract_str(payload, "repoUrl");
    let lib = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());

    if !local_path.is_empty() {
        let dir = PathBuf::from(&local_path);
        if !dir.is_dir() || !is_allowed_plugin_root(&dir) {
            return Err("Plugin folder is outside allowed Antigravity/Codex plugin directories.".into());
        }
        let skills_root = dir.join("skills");
        let mut installed = 0usize;
        if skills_root.is_dir() {
            for entry in fs::read_dir(&skills_root).into_iter().flatten().flatten() {
                let p = entry.path();
                if fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_symlink()) {
                    continue;
                }
                let skill_file = p.join("SKILL.md");
                if !skill_file.is_file() {
                    continue;
                }
                let sname = entry.file_name().to_string_lossy().into_owned();
                let Ok(md) = fs::read_to_string(&skill_file) else {
                    continue;
                };
                if lib.create(&sname, &md).is_ok() {
                    installed += 1;
                }
            }
        } else if dir.join("SKILL.md").is_file() {
            let md = fs::read_to_string(dir.join("SKILL.md")).map_err(|e| e.to_string())?;
            lib.create(&name, &md)?;
            installed = 1;
        }
        if installed == 0 {
            return Err(format!("No SKILL.md files found in '{name}'."));
        }
        return Ok(format!("Imported {installed} skill(s) from '{name}' into MochiAgent (secrets & hooks skipped)."));
    }

    if !raw_skill_url.is_empty() {
        let md = fetch_raw_markdown(&raw_skill_url)?;
        lib.create(&name, &md)?;
        return Ok(format!("Installed skill '{name}' from openai/skills."));
    }

    if repo_url.starts_with("https://github.com/") {
        let slug = repo_url
            .trim_start_matches("https://github.com/")
            .trim_end_matches(".git")
            .trim_end_matches('/');
        let parts: Vec<&str> = slug.split('/').collect();
        if parts.len() >= 2 {
            let base = format!("https://raw.githubusercontent.com/{}/{}/HEAD/", parts[0], parts[1]);
            for candidate in [
                format!("{base}SKILL.md"),
                format!("{base}skills/{name}/SKILL.md"),
                format!("{base}skills/{}/SKILL.md", parts[1]),
            ] {
                if let Ok(md) = fetch_raw_markdown(&candidate) {
                    lib.create(&name, &md)?;
                    return Ok(format!("Installed '{name}' SKILL.md from {}.", parts[0]));
                }
            }
        }
        return Err(format!("No top-level SKILL.md found in repo for '{name}'. Click Repo to inspect setup or MCP docs."));
    }

    Err(format!("'{name}' has no installable local plugin path or public SKILL.md URL."))
}

pub fn open_external_url(payload: &Value) -> Result<(), String> {
    let url = extract_str(payload, "url");
    if !is_https_or_http(&url) {
        return Err("Only http/https URLs can be opened externally.".into());
    }
    #[cfg(target_os = "macos")]
    let mut cmd = Command::new("/usr/bin/open");
    #[cfg(not(target_os = "macos"))]
    let mut cmd = Command::new("xdg-open");
    cmd.arg(&url)
        .spawn()
        .map_err(|e| format!("Failed to open URL: {e}"))?;
    Ok(())
}

pub fn catalog_json(items: Vec<PluginCatalogItem>) -> Value {
    json!(items)
}

fn add_featured_motion_plugins(items: &mut BTreeMap<String, PluginCatalogItem>) {
    let entries = [
        (
            "mcp-registry:remotion-official",
            "remotion",
            "Remotion MCP",
            "Remotion Team",
            "Official Streamable HTTP MCP server for React/TypeScript video scaffolding, docs, and programmatic rendering.",
            "Source-available",
            "https://www.remotion.dev/docs/",
            "https://github.com/remotion-dev/remotion",
            "https://remotion.dev/mcp",
        ),
        (
            "mcp-registry:video-audio-mcp",
            "video-audio-mcp",
            "Video Audio MCP (FFmpeg)",
            "misbahsy",
            "Python FastMCP wrapper for FFmpeg: trimming, scaling, aspect ratio padding, audio mixing, silence removal, and transitions.",
            "MIT",
            "https://github.com/misbahsy/video-audio-mcp",
            "https://github.com/misbahsy/video-audio-mcp",
            "",
        ),
        (
            "mcp-registry:mcp-video-editor",
            "mcp-video-editor",
            "MCP Video Editor (FFmpeg + Whisper)",
            "chandler767",
            "Go-based MCP server exposing 20+ FFmpeg operations plus OpenAI Whisper transcription and subtitle burning.",
            "MIT",
            "https://github.com/chandler767/mcp-video-editor",
            "https://github.com/chandler767/mcp-video-editor",
            "",
        ),
        (
            "mcp-registry:remocn",
            "remocn",
            "Remocn Motion Registry",
            "remocn.dev",
            "Open-source shadcn-style motion component registry and skill setup for building polished Remotion scenes faster.",
            "MIT",
            "https://remocn.dev",
            "https://remocn.dev",
            "",
        ),
    ];
    for (id, name, display, author, desc, lic, home, repo, remote) in entries {
        items.entry(id.to_string()).or_insert_with(|| PluginCatalogItem {
            id: id.into(),
            name: name.into(),
            display_name: display.into(),
            source: "mcp-registry".into(),
            author: author.into(),
            version: "featured".into(),
            description: desc.into(),
            license: lic.into(),
            category: "Design & Media".into(),
            homepage: home.into(),
            repo_url: repo.into(),
            raw_skill_url: String::new(),
            remote_mcp_url: remote.into(),
            mcp_command: String::new(),
            mcp_args: Vec::new(),
            local_path: String::new(),
            skill_count: 0,
            mcp_count: usize::from(!remote.is_empty()),
            keywords: vec!["motion".into(), "video".into()],
            installed: false,
            compat: if !remote.is_empty() { "compatible" } else { "open-source" }.into(),
            needs_auth: false,
        });
    }
}
