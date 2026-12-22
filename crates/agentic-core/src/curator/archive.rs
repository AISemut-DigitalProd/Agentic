use std::fs;
use std::path::PathBuf;

use crate::skills::{NESTED_SKILL_FILE, SkillEntry, SkillLibrary};

pub const ARCHIVE_DIR: &str = ".archive";

pub fn archive_skill(
    library: &SkillLibrary,
    entry: &SkillEntry,
    now: u64,
) -> Result<PathBuf, String> {
    let is_nested = entry
        .path
        .file_name()
        .is_some_and(|name| name == NESTED_SKILL_FILE);
    let source = match (is_nested, entry.path.parent()) {
        (true, Some(parent)) => parent.to_path_buf(),
        _ => entry.path.clone(),
    };
    let archive_dir = library.dir().join(ARCHIVE_DIR);
    fs::create_dir_all(&archive_dir).map_err(|error| error.to_string())?;
    let file_name = source.file_name().ok_or("Skill path has no name")?;
    let mut target = archive_dir.join(file_name);
    if target.exists() {
        let mut taken = file_name.to_os_string();
        taken.push(format!(".{now}"));
        target = archive_dir.join(taken);
    }
    fs::rename(&source, &target).map_err(|error| error.to_string())?;
    Ok(target)
}
