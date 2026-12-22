use std::fs;

use agentic_core::skills::list_import_candidates;
use tempfile::TempDir;

#[test]
fn lists_cursor_skill_folders() {
    let home = TempDir::new().unwrap();
    let skill_dir = home.path().join(".cursor/skills/review");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(skill_dir.join("SKILL.md"), "# Review\n").unwrap();
    let candidates = list_import_candidates(home.path());
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].agent, "cursor");
    assert_eq!(candidates[0].name, "review");
}
