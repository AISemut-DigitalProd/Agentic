use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use agentic_core::settings::AppPaths;
use agentic_core::skills::{
    ImportChoice, MAX_IMPORT_BYTES, SkillLibrary, import_skills, list_import_candidates,
};
use agentic_core::write_approval::{PROVENANCE_KEY, is_agent_made_markdown};
use tempfile::TempDir;

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn choice(agent: &str, name: &str) -> ImportChoice {
    ImportChoice {
        agent: agent.into(),
        name: name.into(),
    }
}

fn setup() -> (TempDir, TempDir, SkillLibrary) {
    let home = TempDir::new().unwrap();
    let data = TempDir::new().unwrap();
    let paths = AppPaths::at(data.path());
    let lib = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    (home, data, lib)
}

#[test]
fn lists_candidates_from_every_agent_folder() {
    let (home, _data, _lib) = setup();
    write(&home.path().join(".claude/skills/a.md"), "# A\n");
    write(&home.path().join(".codex/skills/b/SKILL.md"), "# B\n");
    write(&home.path().join(".gemini/config/skills/c.md"), "# C\n");
    write(&home.path().join(".hermes/skills/d.md"), "# D\n");
    write(&home.path().join(".agents/skills/e/SKILL.md"), "# E\n");
    write(&home.path().join(".agents/skills/notes.txt"), "no");
    let found: Vec<String> = list_import_candidates(home.path())
        .iter()
        .map(|c| format!("{}/{}", c.agent, c.name))
        .collect();
    assert_eq!(
        found,
        ["agents/e", "claude/a", "codex/b", "gemini/c", "hermes/d"]
    );
}

#[test]
fn copies_chosen_skill_with_origin_and_leaves_source_untouched() {
    let (home, _data, lib) = setup();
    let source = home.path().join(".claude/skills/checkout.md");
    write(&source, "---\ndescription: Pay\n---\n# Checkout\n");
    let before = fs::read_to_string(&source).unwrap();
    let report = import_skills(home.path(), &lib, &[choice("claude", "checkout")]);
    assert_eq!(report.imported, ["claude/checkout"]);
    let copied = fs::read_to_string(lib.dir().join("checkout.md")).unwrap();
    assert!(copied.contains(&format!("{PROVENANCE_KEY}: imported")));
    assert!(copied.contains("imported_from: claude"));
    assert!(copied.contains("description: Pay"));
    assert!(!is_agent_made_markdown(&copied));
    assert_eq!(fs::read_to_string(&source).unwrap(), before);
    assert!(lib.find("checkout").is_some());
}

#[test]
fn existing_skill_is_a_conflict_and_not_overwritten() {
    let (home, _data, lib) = setup();
    write(&home.path().join(".codex/skills/pay.md"), "# Imported\n");
    write(&lib.dir().join("pay.md"), "# Mine\n");
    let report = import_skills(home.path(), &lib, &[choice("codex", "pay")]);
    assert_eq!(report.conflicts, ["codex/pay"]);
    assert!(report.imported.is_empty());
    assert_eq!(
        fs::read_to_string(lib.dir().join("pay.md")).unwrap(),
        "# Mine\n"
    );
}

#[test]
fn skips_oversized_files_and_escaping_symlinks() {
    let (home, _data, lib) = setup();
    let outside = TempDir::new().unwrap();
    write(&outside.path().join("secret.md"), "# Secret\n");
    let skills = home.path().join(".claude/skills");
    write(
        &skills.join("big.md"),
        &"x".repeat(MAX_IMPORT_BYTES as usize + 1),
    );
    symlink(outside.path().join("secret.md"), skills.join("leak.md")).unwrap();
    write(&skills.join("ok.md"), "# Ok\n");
    let found: Vec<String> = list_import_candidates(home.path())
        .into_iter()
        .map(|c| c.name)
        .collect();
    assert_eq!(found, ["ok"]);
    let report = import_skills(home.path(), &lib, &[choice("claude", "leak")]);
    assert_eq!(report.failed, ["claude/leak"]);
    assert!(lib.entries().is_empty());
}

#[test]
fn unknown_choice_fails_and_automatic_search_ignores_sources() {
    let (home, _data, lib) = setup();
    write(&home.path().join(".claude/skills/a.md"), "# A\n");
    assert!(lib.entries().is_empty());
    let report = import_skills(home.path(), &lib, &[choice("claude", "missing")]);
    assert_eq!(report.failed, ["claude/missing"]);
}
