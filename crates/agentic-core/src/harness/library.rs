use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use super::lesson::{
    HarnessLesson, HarnessLibrary, MAX_LESSON_CHARS, MAX_LESSON_KEYWORDS, lesson_id,
    normalize_keywords, normalize_text, weakens_security,
};
use super::reflect::Reflection;
use crate::diagnostics::{log_ai_error, path_error};
use crate::settings::write_private;

pub const LIBRARY_SAVE_STAGE: &str = "harness.library";
pub const MAX_LESSONS: usize = 60;
const GENERAL_SCOPE: &str = "general";

pub fn load_library_at(path: &Path) -> HarnessLibrary {
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

pub fn save_library_at(path: &Path, library: &HarnessLibrary) {
    if let Some(parent) = path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        log_ai_error(LIBRARY_SAVE_STAGE, &path_error(path, &error));
    }
    let json = match serde_json::to_string_pretty(library) {
        Ok(json) => json,
        Err(error) => {
            log_ai_error(LIBRARY_SAVE_STAGE, &path_error(path, &error));
            return;
        }
    };
    if let Err(error) = write_private(path, &json) {
        log_ai_error(LIBRARY_SAVE_STAGE, &path_error(path, &error));
    }
}

pub fn record_lesson_at(path: &Path, reflection: &Reflection, positive: bool) {
    let lesson = reflection.lesson.trim();
    if lesson.is_empty() || weakens_security(lesson) {
        return;
    }
    let normalized = normalize_text(lesson);
    let scope = match reflection.scope.trim() {
        "" => GENERAL_SCOPE,
        scope => scope,
    };
    let mut library = load_library_at(path);
    let now = now_unix();
    let id = lesson_id(&reflection.kind, scope, &normalized);
    let existing = library.lessons.iter_mut().find(|entry| {
        entry.kind == reflection.kind
            && entry.scope == scope
            && normalize_text(&entry.lesson) == normalized
    });
    match existing {
        Some(entry) => merge_evidence(entry, &reflection.keywords, positive, now),
        None => library.lessons.push(HarnessLesson {
            id: id.clone(),
            kind: reflection.kind.clone(),
            scope: scope.to_string(),
            lesson: lesson.chars().take(MAX_LESSON_CHARS).collect(),
            keywords: normalize_keywords(&reflection.keywords),
            successes: u32::from(positive),
            failures: u32::from(!positive),
            updated_at: now,
        }),
    }
    evict_weakest(&mut library, &id);
    save_library_at(path, &library);
}

fn merge_evidence(entry: &mut HarnessLesson, keywords: &[String], positive: bool, now: u64) {
    if positive {
        entry.successes = entry.successes.saturating_add(1);
    } else {
        entry.failures = entry.failures.saturating_add(1);
    }
    entry.updated_at = now;
    for keyword in normalize_keywords(keywords) {
        if entry.keywords.len() >= MAX_LESSON_KEYWORDS {
            break;
        }
        if !entry.keywords.contains(&keyword) {
            entry.keywords.push(keyword);
        }
    }
}

fn evict_weakest(library: &mut HarnessLibrary, keep_id: &str) {
    while library.lessons.len() > MAX_LESSONS {
        let victim = library
            .lessons
            .iter()
            .enumerate()
            .filter(|(_, lesson)| lesson.id != keep_id)
            .min_by_key(|(index, lesson)| (lesson.balance(), lesson.updated_at, *index))
            .map(|(index, _)| index);
        let Some(index) = victim else {
            return;
        };
        library.lessons.remove(index);
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}
