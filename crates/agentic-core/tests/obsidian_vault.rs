use agentic_core::obsidian::{
    build_vault_graph, default_hermes_skills_dir, extract_wikilinks, parse_frontmatter,
    parse_unified_mcps, parse_unified_skills, read_note, redact_secrets, remember_to_vault,
    safe_vault_file, scan_hermes_ops_skills, search_vault,
};
use tempfile::tempdir;

#[test]
fn vault_memory_search_redaction_and_graph_work() {
    let dir = tempdir().unwrap();
    let vault = dir.path();
    std::fs::write(vault.join("00 - Master Agent Brain Hub.md"), "# Brain Hub\n").unwrap();
    let rel = remember_to_vault(
        vault,
        "Slancar Graph Sync",
        "Architecture note.\napi_key: super-secret-value-123\nLinks [[00 - Master Agent Brain Hub]]",
        "MochiAgent",
        &["graph".into()],
    )
    .unwrap();
    let raw = read_note(vault, &rel).unwrap();
    assert!(!raw.contains("super-secret-value-123"));
    assert!(raw.contains("[REDACTED]"));
    let (meta, _) = parse_frontmatter(&raw);
    assert_eq!(meta.get("project").map(String::as_str), Some("MochiAgent"));
    assert!(extract_wikilinks(&raw).contains(&"00 - Master Agent Brain Hub".to_string()));
    assert!(safe_vault_file(vault, "../etc/passwd").is_err());

    let hits = search_vault(vault, "Slancar", 10);
    assert_eq!(hits.len(), 1);

    let graph = build_vault_graph(vault, 50);
    assert!(graph.stats.exists);
    assert_eq!(graph.stats.memories, 1);
    assert!(graph.nodes.len() >= 4);
    assert!(!graph.edges.is_empty());
    assert!(redact_secrets("token=abcd1234567890").contains("[REDACTED]"));
}

#[test]
fn unified_marketplace_catalog_parses_skills_and_mcps() {
    let dir = tempdir().unwrap();
    let shared = dir.path().join("Shared Memory & Knowledge");
    std::fs::create_dir_all(&shared).unwrap();
    std::fs::write(
        shared.join("00 - Unified Skills Registry.md"),
        "| **`postgres-pro`** | Optimize PostgreSQL queries | `/tmp/postgres-pro/SKILL.md` |\n\
         | **`ui-ux-pro-max`** | Premium UI design system | `/tmp/ui-ux/SKILL.md` |\n",
    )
    .unwrap();
    std::fs::write(
        shared.join("mcp-registry.json"),
        r#"{"mcpServers":{"context7":{"command":"npx","args":["-y","@upstash/context7-mcp"],"sources":["antigravity"]}}}"#,
    )
    .unwrap();
    let skills = parse_unified_skills(dir.path());
    assert!(skills.iter().any(|s| s.name == "postgres-pro"));
    assert!(skills.iter().any(|s| s.name == "ui-ux-pro-max"));

    let mcps = parse_unified_mcps(dir.path());
    assert!(mcps.iter().any(|m| m.name == "context7"));
    assert!(mcps.len() >= 5);

    let live = std::path::Path::new("/Users/obiesan/Documents/Obsidian Vault");
    if live.exists() {
        let live_skills = parse_unified_skills(live);
        assert!(live_skills.len() >= 300, "expected >=300 live skills, got {}", live_skills.len());
    }
    let hermes_dir = default_hermes_skills_dir();
    if hermes_dir.is_dir() {
        let hermes = scan_hermes_ops_skills(&hermes_dir);
        assert!(hermes.len() >= 50, "expected >=50 Hermes ops skills, got {}", hermes.len());
        assert!(hermes.iter().all(|s| s.category == "Hermes Ops" && s.source == "hermes-ops"));
    }
}
