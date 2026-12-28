use agentic_core::curator::UsageStore;
use agentic_core::settings::AppPaths;
use agentic_core::skills::SkillLibrary;
use tempfile::TempDir;

const SKILL_NAME: &str = "kurs-harian";
const RECORDED_AT: u64 = 1_798_000_000;

fn library_with_used_skill() -> (TempDir, SkillLibrary) {
    let data = TempDir::new().unwrap();
    let paths = AppPaths::at(data.path());
    let library = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    library.create(SKILL_NAME, "# Kurs\n").unwrap();
    library.record_use(SKILL_NAME);
    library.record_outcome(SKILL_NAME, true);
    UsageStore::in_skills_dir(library.dir()).record_use(SKILL_NAME, RECORDED_AT);
    (data, library)
}

fn assert_stats_forgotten(library: &SkillLibrary) {
    assert!(!library.ledger().contains_key(SKILL_NAME));
    let usage = UsageStore::in_skills_dir(library.dir()).load();
    assert!(!usage.contains_key(SKILL_NAME));
}

#[test]
fn deleting_from_the_library_page_forgets_the_skill_stats() {
    let (_data, library) = library_with_used_skill();
    library.delete_skill(SKILL_NAME).unwrap();
    assert_stats_forgotten(&library);
}

#[test]
fn deleting_through_the_agent_forgets_the_skill_stats() {
    let (_data, library) = library_with_used_skill();
    library.delete(SKILL_NAME).unwrap();
    assert_stats_forgotten(&library);
}

#[test]
fn a_recreated_skill_starts_without_the_old_record() {
    let (_data, library) = library_with_used_skill();
    library.delete_skill(SKILL_NAME).unwrap();
    library.create(SKILL_NAME, "# Kurs baru\n").unwrap();
    assert!(library.pitfalls_summary(SKILL_NAME).is_none());
    assert!(library.ledger().is_empty());
}
