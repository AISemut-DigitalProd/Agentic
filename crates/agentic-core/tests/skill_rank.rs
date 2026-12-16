use std::fs;
use std::path::Path;

use agentic_core::settings::AppPaths;
use agentic_core::skills::{SKILL_SOURCE, SkillLibrary, SkillStats, parse_header};
use tempfile::TempDir;

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn library(root: &Path) -> SkillLibrary {
    let paths = AppPaths::at(root);
    SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file())
}

fn seeded() -> (TempDir, SkillLibrary) {
    let dir = TempDir::new().unwrap();
    let lib = library(dir.path());
    write(
        &lib.dir().join("checkout.md"),
        "---\nname: checkout\ndescription: Finish a checkout form\ntags: [ecommerce, payment]\n---\n# Checkout\n## Steps\n1. pay\n",
    );
    write(
        &lib.dir().join("shopping.md"),
        "# Shopping\n## Checkout guidance\nOpen cart first.\n",
    );
    write(
        &lib.dir().join("translate.md"),
        "# Translate\nConvert text to English.\n",
    );
    write(
        &lib.dir().join("pay").join("SKILL.md"),
        "# Pay\nClick pay button.\n",
    );
    (dir, lib)
}

fn names(hits: &[String]) -> Vec<&str> {
    hits.iter()
        .map(|hit| hit.split(' ').next().unwrap())
        .collect()
}

fn save_ledger(lib: &SkillLibrary, name: &str, stats: SkillStats) {
    let ledger = std::collections::HashMap::from([(name.to_string(), stats)]);
    write(lib.ledger_path(), &serde_json::to_string(&ledger).unwrap());
}

#[test]
fn discovers_flat_and_nested_skills_sorted() {
    let (_dir, lib) = seeded();
    let entries = lib.entries();
    let found: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(found, ["checkout", "pay", "shopping", "translate"]);
    assert!(entries.iter().all(|e| e.source == SKILL_SOURCE));
    assert!(entries[1].path.ends_with("pay/SKILL.md"));
}

#[test]
fn never_reads_other_agent_skill_folders() {
    let dir = TempDir::new().unwrap();
    for other in [
        ".claude/skills",
        ".codex/skills",
        ".gemini/config/skills",
        ".agents/skills",
    ] {
        write(&dir.path().join(other).join("checkout.md"), "# Checkout\n");
    }
    let lib = library(dir.path());
    assert!(lib.entries().is_empty());
    assert!(lib.search("checkout", 15).is_empty());
    assert!(lib.find("checkout").is_none());
}

#[test]
fn ranks_exact_name_above_heading_match_and_drops_unrelated() {
    let (_dir, lib) = seeded();
    let hits = lib.search("checkout", 15);
    assert_eq!(names(&hits), ["checkout", "shopping"]);
    assert_eq!(hits[0], "checkout [aisemut-agentic] Finish a checkout form");
    assert_eq!(hits[1], "shopping [aisemut-agentic] Open cart first.");
}

#[test]
fn prefix_terms_match_and_empty_query_lists_all() {
    let (_dir, lib) = seeded();
    assert_eq!(names(&lib.search("checko", 15))[0], "checkout");
    assert_eq!(lib.search("", 15).len(), 4);
    assert_eq!(lib.search("", 2).len(), 2);
}

#[test]
fn ledger_success_boosts_and_needs_review_penalizes() {
    let (_dir, lib) = seeded();
    let strong = SkillStats {
        uses: 5,
        successes: 5,
        ..SkillStats::default()
    };
    save_ledger(&lib, "shopping", strong);
    let hits = lib.search("open cart", 15);
    assert!(hits[0].ends_with("(used 5x, 100% ok)"), "{hits:?}");
    let weak = SkillStats {
        uses: 4,
        successes: 1,
        failures: 3,
        ..SkillStats::default()
    };
    save_ledger(&lib, "pay", weak);
    let flagged = lib.search("pay", 15);
    let pay = flagged.iter().find(|hit| hit.starts_with("pay ")).unwrap();
    assert!(pay.ends_with("(used 4x, 25% ok) [needs-review]"), "{pay}");
}

#[test]
fn find_matches_case_insensitive_then_partial_and_rejects_traversal() {
    let (_dir, lib) = seeded();
    assert_eq!(lib.find("CHECKOUT").unwrap().name, "checkout");
    assert_eq!(lib.find("shop").unwrap().name, "shopping");
    assert!(lib.find("../checkout").is_none());
    assert!(lib.find("a/b").is_none());
    assert!(lib.file_for("pay").unwrap().ends_with("pay/SKILL.md"));
}

#[test]
fn header_reads_frontmatter_headings_and_fallback() {
    let header =
        parse_header("---\ndescription: \"Do it\"\ntags: [a, \"b\"]\n---\n# Title\n## Step\n");
    assert_eq!(header.description, "Do it");
    assert_eq!(header.tags, ["a", "b"]);
    assert_eq!(header.headings, ["Title", "Step"]);
    assert_eq!(
        parse_header("# T\n\nFirst line.\n").description,
        "First line."
    );
}

#[test]
fn header_reads_only_first_four_kilobytes() {
    let (_dir, lib) = seeded();
    let text = format!("# Big\n{}\nhiddenword\n", "x ".repeat(3000));
    write(&lib.dir().join("big.md"), &text);
    assert!(lib.search("hiddenword", 15).is_empty());
}
