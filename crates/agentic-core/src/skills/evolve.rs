use std::fs;
use std::path::Path;

use crate::settings::write_private;

const LEARNED_HEADING: &str = "## Learned Improvements";
const TARGET_MISSING: &str = "Target text not found in the skill file.";

pub fn evolve_skill_file(
    path: &Path,
    lesson: &str,
    target: Option<&str>,
    replacement: Option<&str>,
) -> Result<String, String> {
    let mut text = read_skill(path)?;
    let lesson = lesson.trim();
    if lesson.is_empty() {
        return Err("Lesson is empty.".into());
    }
    let mut patched = false;
    if let (Some(target), Some(replacement)) = (target, replacement)
        && !target.is_empty()
    {
        if !text.contains(target) {
            return Err(TARGET_MISSING.into());
        }
        text = text.replacen(target, replacement, 1);
        patched = true;
    }
    add_lesson(&mut text, lesson);
    write_private(path, &text).map_err(|error| error.to_string())?;
    let kind = if patched {
        "patched + lesson recorded"
    } else {
        "lesson recorded"
    };
    Ok(format!("Skill {} evolved ({kind}).", path.display()))
}

pub fn patch_skill_file(path: &Path, target: &str, replacement: &str) -> Result<String, String> {
    let old = read_skill(path)?;
    if target.is_empty() || !old.contains(target) {
        return Err(TARGET_MISSING.into());
    }
    let new = old.replacen(target, replacement, 1);
    write_private(path, &new).map_err(|error| error.to_string())?;
    Ok(format!("Skill {} patched.", path.display()))
}

fn read_skill(path: &Path) -> Result<String, String> {
    if !path.exists() {
        return Err(format!("Skill not found at {}", path.display()));
    }
    fs::read_to_string(path).map_err(|error| error.to_string())
}

fn add_lesson(text: &mut String, lesson: &str) {
    let bullet = format!("- {lesson}");
    if text.lines().any(|line| line.trim() == bullet) {
        return;
    }
    let Some(index) = text.find(LEARNED_HEADING) else {
        if !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&format!("\n{LEARNED_HEADING}\n{bullet}\n"));
        return;
    };
    match text[index..].find('\n') {
        Some(offset) => text.insert_str(index + offset + 1, &format!("{bullet}\n")),
        None => text.push_str(&format!("\n{bullet}\n")),
    }
}
