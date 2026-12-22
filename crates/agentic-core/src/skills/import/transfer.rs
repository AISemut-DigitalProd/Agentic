use std::fs;
use std::path::Path;

use super::scan::list_import_candidates;
use super::{ImportCandidate, ImportChoice, ImportReport};
use crate::settings::write_private;
use crate::skills::SkillLibrary;
use crate::write_approval::{SkillAuthor, tag_skill_markdown};

pub const IMPORTED_FROM_KEY: &str = "imported_from";
const SKILL_EXTENSION: &str = "md";

pub fn import_skills(home: &Path, library: &SkillLibrary, chosen: &[ImportChoice]) -> ImportReport {
    let candidates = list_import_candidates(home);
    let mut report = ImportReport::default();
    for choice in chosen {
        let label = format!("{}/{}", choice.agent, choice.name);
        let found = candidates
            .iter()
            .find(|c| c.agent == choice.agent && c.name == choice.name);
        match found.map(|candidate| import_one(library, candidate)) {
            Some(Ok(true)) => report.imported.push(label),
            Some(Ok(false)) => report.conflicts.push(label),
            Some(Err(_)) | None => report.failed.push(label),
        }
    }
    report
}

fn import_one(library: &SkillLibrary, candidate: &ImportCandidate) -> Result<bool, String> {
    let target = library
        .dir()
        .join(format!("{}.{SKILL_EXTENSION}", candidate.name));
    if library.file_for(&candidate.name).is_some() || target.exists() {
        return Ok(false);
    }
    let body = fs::read_to_string(&candidate.path).map_err(|error| error.to_string())?;
    fs::create_dir_all(library.dir()).map_err(|error| error.to_string())?;
    write_private(&target, &mark_imported(&body, &candidate.agent))
        .map_err(|error| error.to_string())?;
    Ok(true)
}

fn mark_imported(body: &str, agent: &str) -> String {
    let tagged = tag_skill_markdown(body, SkillAuthor::Imported);
    let (first, rest) = tagged.split_once('\n').unwrap_or((&tagged, ""));
    format!("{first}\n{IMPORTED_FROM_KEY}: {agent}\n{rest}")
}
