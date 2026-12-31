use agentic_core::settings::AppPaths;
use agentic_core::skills::SkillLibrary;

use crate::args::{Command, USAGE};

pub const NO_SKILLS: &str = "no skills";
const PINNED_MARKER: &str = " [pinned]";
const PIN_WORD: &str = "pin";
const UNPIN_WORD: &str = "unpin";
const LIST_WORD: &str = "list";

#[derive(Debug, PartialEq, Eq)]
pub enum SkillsAction {
    List,
    Pin(String),
    Unpin(String),
}

pub fn parse_skills(rest: &[String]) -> Result<Command, String> {
    let action = match rest {
        [word] if word == LIST_WORD => SkillsAction::List,
        [word, name] if word == PIN_WORD => SkillsAction::Pin(name.clone()),
        [word, name] if word == UNPIN_WORD => SkillsAction::Unpin(name.clone()),
        _ => return Err(USAGE.to_string()),
    };
    Ok(Command::Skills(action))
}

pub fn run_skills(paths: &AppPaths, action: &SkillsAction) -> Result<String, String> {
    let library = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    match action {
        SkillsAction::List => Ok(list_skills(&library)),
        SkillsAction::Pin(name) => library
            .pin_skill(name, true)
            .map(|pinned| format!("pinned {pinned}")),
        SkillsAction::Unpin(name) => library
            .pin_skill(name, false)
            .map(|unpinned| format!("unpinned {unpinned}")),
    }
}

fn list_skills(library: &SkillLibrary) -> String {
    let pinned = library.pinned_names();
    let lines: Vec<String> = library
        .entries()
        .iter()
        .map(|entry| match pinned.contains(&entry.name) {
            true => format!("{}{PINNED_MARKER}", entry.name),
            false => entry.name.clone(),
        })
        .collect();
    match lines.is_empty() {
        true => NO_SKILLS.to_string(),
        false => lines.join("\n"),
    }
}
