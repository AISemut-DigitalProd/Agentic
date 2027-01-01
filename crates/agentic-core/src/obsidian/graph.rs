use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use serde::Serialize;

use super::parse::{collect_markdown_files, extract_wikilinks, parse_frontmatter};
use super::vault::{MASTER_HUB_MD, MCP_REGISTRY_JSON, SHARED_MEMORIES_DIR, SKILLS_REGISTRY_MD};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphNode {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub path: String,
    pub project: String,
    pub agent: String,
    pub degree: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphEdge {
    pub source: String,
    pub target: String,
    pub relation: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultStats {
    pub exists: bool,
    pub memories: usize,
    pub skills: usize,
    pub mcp_servers: usize,
    pub projects: usize,
    pub agents: usize,
    pub total_notes: usize,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultGraph {
    pub stats: VaultStats,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

struct Builder {
    nodes: HashMap<String, GraphNode>,
    by_stem: HashMap<String, String>,
    edges: Vec<GraphEdge>,
    seen: HashSet<(String, String)>,
}

impl Builder {
    fn new() -> Self {
        Self { nodes: HashMap::new(), by_stem: HashMap::new(), edges: Vec::new(), seen: HashSet::new() }
    }

    fn add_node(&mut self, id: &str, label: &str, kind: &str, path: &str, project: &str, agent: &str) {
        let key = id.to_string();
        self.nodes.entry(key.clone()).or_insert_with(|| GraphNode {
            id: key.clone(),
            label: label.chars().take(48).collect(),
            kind: kind.to_string(),
            path: path.to_string(),
            project: project.to_string(),
            agent: agent.to_string(),
            degree: 0,
        });
        let stem = label.trim().to_ascii_lowercase();
        if !stem.is_empty() {
            self.by_stem.entry(stem).or_insert(key);
        }
    }

    fn add_edge(&mut self, source: &str, target: &str, relation: &str) {
        if source == target || !self.nodes.contains_key(source) || !self.nodes.contains_key(target) {
            return;
        }
        let pair = if source < target { (source.into(), target.into()) } else { (target.into(), source.into()) };
        if !self.seen.insert(pair) { return; }
        if let Some(n) = self.nodes.get_mut(source) { n.degree += 1; }
        if let Some(n) = self.nodes.get_mut(target) { n.degree += 1; }
        self.edges.push(GraphEdge { source: source.into(), target: target.into(), relation: relation.into() });
    }
}

pub fn build_vault_graph(vault: &Path, max_memories: usize) -> VaultGraph {
    if !vault.is_dir() { return VaultGraph::default(); }
    let mut b = Builder::new();
    let hub_id = "hub:master";
    b.add_node(hub_id, "Master Agent Brain Hub", "hub", MASTER_HUB_MD, "", "");
    let all_md = collect_markdown_files(vault, 3);
    let total_notes = all_md.len();
    let mut mem_files: Vec<_> = all_md.iter().filter(|(p, _)| p.to_string_lossy().contains(SHARED_MEMORIES_DIR)).cloned().collect();
    mem_files.sort_by(|a, b| b.1.cmp(&a.1));
    let total_memories = mem_files.len();
    let mut pending_links: Vec<(String, Vec<String>)> = Vec::new();
    let (mut projects, mut agents) = (HashSet::new(), HashSet::new());
    for (path, _) in mem_files.into_iter().take(max_memories) {
        let Ok(text) = fs::read_to_string(&path) else { continue };
        let rel = path.strip_prefix(vault).unwrap_or(&path).to_string_lossy().replace('\\', "/");
        let (meta, _) = parse_frontmatter(&text);
        let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let title = meta.get("title").cloned().unwrap_or_else(|| stem.clone());
        let project = meta.get("project").cloned().unwrap_or_else(|| "global".into());
        let agent = meta.get("agent").cloned().unwrap_or_else(|| "shared".into());
        let nid = format!("mem:{rel}");
        b.add_node(&nid, &title, "memory", &rel, &project, &agent);
        b.by_stem.insert(stem.to_ascii_lowercase(), nid.clone());
        let pid = format!("proj:{}", project.to_ascii_lowercase());
        projects.insert(project.clone());
        b.add_node(&pid, &project, "project", "", &project, "");
        b.add_edge(&nid, &pid, "project");
        b.add_edge(&pid, hub_id, "hub");
        let aid = format!("agent:{}", agent.to_ascii_lowercase());
        agents.insert(agent.clone());
        b.add_node(&aid, &agent, "agent", "", "", &agent);
        b.add_edge(&nid, &aid, "agent");
        b.add_edge(&aid, hub_id, "hub");
        pending_links.push((nid, extract_wikilinks(&text)));
    }
    for (path, _) in all_md.iter().filter(|(p, _)| p.parent() == Some(vault)).take(20) {
        let Ok(text) = fs::read_to_string(path) else { continue };
        let rel = path.strip_prefix(vault).unwrap_or(path).to_string_lossy().replace('\\', "/");
        let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let nid = if rel == MASTER_HUB_MD { hub_id.to_string() } else { format!("note:{rel}") };
        b.add_node(&nid, &stem, if rel == MASTER_HUB_MD { "hub" } else { "note" }, &rel, "", "");
        b.add_edge(&nid, hub_id, "note");
        pending_links.push((nid, extract_wikilinks(&text)));
    }
    let mcp_servers = add_mcp_nodes(vault, &mut b, hub_id);
    let skills = add_skill_nodes(vault, &mut b, hub_id);
    for (src, targets) in pending_links {
        for target in targets {
            if let Some(tid) = b.by_stem.get(&target.to_ascii_lowercase()).cloned() {
                b.add_edge(&src, &tid, "wikilink");
            }
        }
    }
    let mut nodes: Vec<GraphNode> = b.nodes.into_values().collect();
    nodes.sort_by(|a, b| b.degree.cmp(&a.degree).then_with(|| a.label.cmp(&b.label)));
    VaultGraph {
        stats: VaultStats { exists: true, memories: total_memories, skills, mcp_servers, projects: projects.len(), agents: agents.len(), total_notes },
        nodes,
        edges: b.edges,
    }
}

fn add_mcp_nodes(vault: &Path, b: &mut Builder, hub_id: &str) -> usize {
    let Ok(raw) = fs::read_to_string(vault.join(MCP_REGISTRY_JSON)) else { return 0 };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else { return 0 };
    let Some(map) = val["mcpServers"].as_object() else { return 0 };
    for name in map.keys() {
        let id = format!("mcp:{name}");
        b.add_node(&id, name, "mcp", MCP_REGISTRY_JSON, "", "");
        b.add_edge(&id, hub_id, "registry");
    }
    map.len()
}

fn add_skill_nodes(vault: &Path, b: &mut Builder, hub_id: &str) -> usize {
    let skills = super::catalog::parse_unified_skills(vault);
    if skills.is_empty() { return 0; }
    let reg_id = "skill:registry";
    b.add_node(reg_id, "Unified Skills Registry", "skill", SKILLS_REGISTRY_MD, "", "");
    b.add_edge(reg_id, hub_id, "registry");
    for s in skills.iter().take(24) {
        let id = format!("skill:{}", s.name);
        b.add_node(&id, &s.name, "skill", SKILLS_REGISTRY_MD, "", "");
        b.add_edge(&id, reg_id, "skill");
    }
    skills.len()
}
