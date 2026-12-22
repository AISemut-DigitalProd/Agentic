use std::fs;

use agentic_core::prompt::SYSTEM_PROMPT;
use agentic_core::settings::AppPaths;
use agentic_core::skills::{DEFAULT_SKILLS, SkillLibrary};
use tempfile::TempDir;

const MOCHI_DEFAULT_SKILL_COUNT: usize = 37;
const PROMPT_SKILL_LIST_MARKER: &str = "Default skills available (";

fn library() -> (TempDir, SkillLibrary) {
    let dir = TempDir::new().unwrap();
    let paths = AppPaths::at(dir.path());
    let lib = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    (dir, lib)
}

#[test]
fn ports_every_mochi_default_skill_once() {
    let mut names: Vec<&str> = DEFAULT_SKILLS.iter().map(|(name, _)| *name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), MOCHI_DEFAULT_SKILL_COUNT);
    assert!(
        DEFAULT_SKILLS
            .iter()
            .all(|(_, body)| !body.trim().is_empty())
    );
    assert!(
        DEFAULT_SKILLS
            .iter()
            .all(|(_, body)| !body.contains("Slancar"))
    );
}

#[test]
fn every_skill_named_in_the_system_prompt_is_bundled() {
    let start =
        SYSTEM_PROMPT.find(PROMPT_SKILL_LIST_MARKER).unwrap() + PROMPT_SKILL_LIST_MARKER.len();
    let listed = &SYSTEM_PROMPT[start..start + SYSTEM_PROMPT[start..].find(')').unwrap()];
    for name in listed.split(',').map(str::trim) {
        assert!(
            DEFAULT_SKILLS.iter().any(|(bundled, _)| *bundled == name),
            "system prompt names {name} but it is not bundled"
        );
    }
}

#[test]
fn writes_missing_defaults_verbatim_and_only_once() {
    let (_dir, lib) = library();
    assert_eq!(lib.ensure_default_skills(), MOCHI_DEFAULT_SKILL_COUNT);
    for (name, body) in DEFAULT_SKILLS {
        let written = fs::read_to_string(lib.dir().join(format!("{name}.md"))).unwrap();
        assert_eq!(written, *body);
    }
    assert_eq!(lib.ensure_default_skills(), 0);
    assert_eq!(lib.entries().len(), MOCHI_DEFAULT_SKILL_COUNT);
}

#[test]
fn keeps_a_default_skill_the_user_already_edited() {
    let (_dir, lib) = library();
    fs::create_dir_all(lib.dir()).unwrap();
    fs::write(lib.dir().join("form-automation.md"), "# My form steps\n").unwrap();
    assert_eq!(lib.ensure_default_skills(), MOCHI_DEFAULT_SKILL_COUNT - 1);
    let kept = fs::read_to_string(lib.dir().join("form-automation.md")).unwrap();
    assert_eq!(kept, "# My form steps\n");
}
