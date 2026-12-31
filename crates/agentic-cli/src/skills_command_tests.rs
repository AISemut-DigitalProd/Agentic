use agentic_core::settings::AppPaths;
use agentic_core::skills::SkillLibrary;

use crate::args::{Command, parse};
use crate::skills_command::{NO_SKILLS, SkillsAction, run_skills};

const FIRST_SKILL: &str = "alpha";
const SECOND_SKILL: &str = "beta";

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn paths_with_two_skills() -> (tempfile::TempDir, AppPaths) {
    let app = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(app.path());
    let library = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    library.create(FIRST_SKILL, "# Alpha\n").unwrap();
    library.create(SECOND_SKILL, "# Beta\n").unwrap();
    (app, paths)
}

#[test]
fn skills_arguments_parse() {
    assert_eq!(
        parse(&strings(&["skills", "list"])),
        Ok(Command::Skills(SkillsAction::List))
    );
    assert_eq!(
        parse(&strings(&["skills", "pin", "alpha"])),
        Ok(Command::Skills(SkillsAction::Pin("alpha".into())))
    );
    assert_eq!(
        parse(&strings(&["skills", "unpin", "alpha"])),
        Ok(Command::Skills(SkillsAction::Unpin("alpha".into())))
    );
    assert!(parse(&strings(&["skills", "pin"])).is_err());
    assert!(parse(&strings(&["skills"])).is_err());
}

#[test]
fn list_shows_pinned_skills_first_with_a_marker() {
    let (_app, paths) = paths_with_two_skills();
    assert_eq!(
        run_skills(&paths, &SkillsAction::List).unwrap(),
        "alpha\nbeta"
    );
    run_skills(&paths, &SkillsAction::Pin(SECOND_SKILL.into())).unwrap();
    assert_eq!(
        run_skills(&paths, &SkillsAction::List).unwrap(),
        "beta [pinned]\nalpha"
    );
    run_skills(&paths, &SkillsAction::Unpin(SECOND_SKILL.into())).unwrap();
    assert_eq!(
        run_skills(&paths, &SkillsAction::List).unwrap(),
        "alpha\nbeta"
    );
}

#[test]
fn pinning_an_unknown_skill_is_an_error() {
    let (_app, paths) = paths_with_two_skills();
    assert!(run_skills(&paths, &SkillsAction::Pin("ghost".into())).is_err());
}

#[test]
fn empty_library_reports_no_skills() {
    let app = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(app.path());
    assert_eq!(run_skills(&paths, &SkillsAction::List).unwrap(), NO_SKILLS);
}
