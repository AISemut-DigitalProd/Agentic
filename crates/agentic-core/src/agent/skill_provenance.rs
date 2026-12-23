use std::fs;
use std::path::Path;

use crate::diagnostics::{log_ai_error, path_error};
use crate::settings::write_private;
use crate::write_approval::{SkillAuthor, tag_skill_markdown};

pub const SKILL_PROVENANCE_STAGE: &str = "agent.skill_provenance";

pub(super) fn tag_skill_file(path: &Path, author: SkillAuthor) {
    let tagged = fs::read_to_string(path)
        .and_then(|markdown| write_private(path, &tag_skill_markdown(&markdown, author)));
    if let Err(error) = tagged {
        log_ai_error(SKILL_PROVENANCE_STAGE, &path_error(path, &error));
    }
}
