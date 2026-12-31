use agentic_core::settings::AppPaths;
use agentic_core::skills::{SKILL_PINNED, SkillLibrary};
use tempfile::TempDir;

const PINNED_SKILL: &str = "zeta-flow";
const PLAIN_SKILL: &str = "alpha-flow";

fn library_with_two_skills() -> (TempDir, SkillLibrary) {
    let data = TempDir::new().unwrap();
    let paths = AppPaths::at(data.path());
    let library = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    library.create(PLAIN_SKILL, "# Alpha\n").unwrap();
    library.create(PINNED_SKILL, "# Zeta\n").unwrap();
    (data, library)
}

fn entry_names(library: &SkillLibrary) -> Vec<String> {
    library
        .entries()
        .into_iter()
        .map(|entry| entry.name)
        .collect()
}

#[test]
fn pinned_skills_are_listed_first() {
    let (_data, library) = library_with_two_skills();
    assert_eq!(entry_names(&library), [PLAIN_SKILL, PINNED_SKILL]);
    library.pin_skill(PINNED_SKILL, true).unwrap();
    assert_eq!(entry_names(&library), [PINNED_SKILL, PLAIN_SKILL]);
    assert!(library.is_pinned(PINNED_SKILL));
}

#[test]
fn unpinning_restores_the_name_order() {
    let (_data, library) = library_with_two_skills();
    library.pin_skill(PINNED_SKILL, true).unwrap();
    library.pin_skill(PINNED_SKILL, false).unwrap();
    assert_eq!(entry_names(&library), [PLAIN_SKILL, PINNED_SKILL]);
    assert!(!library.is_pinned(PINNED_SKILL));
}

#[test]
fn pinning_an_unknown_skill_fails() {
    let (_data, library) = library_with_two_skills();
    assert!(library.pin_skill("missing", true).is_err());
}

#[test]
fn pinned_skills_cannot_be_deleted_by_the_agent() {
    let (_data, library) = library_with_two_skills();
    library.pin_skill(PINNED_SKILL, true).unwrap();
    assert_eq!(library.delete(PINNED_SKILL).unwrap_err(), SKILL_PINNED);
    assert!(library.find(PINNED_SKILL).is_some());
    library.pin_skill(PINNED_SKILL, false).unwrap();
    assert!(library.delete(PINNED_SKILL).is_ok());
}
