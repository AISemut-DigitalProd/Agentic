use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use super::lesson::{
    HarnessLesson, HarnessLibrary, MAX_LESSON_CHARS, OverlayKind, lesson_id, normalize_keywords,
    normalize_text, weakens_security,
};
use super::library::{load_library_at, save_library_at};

const GENERAL_SCOPE: &str = "general";

fn parse_kind(raw: &str) -> OverlayKind {
    match raw.trim().to_ascii_lowercase().as_str() {
        "guardrail" | "domain_guardrail" => OverlayKind::DomainGuardrail,
        "worker" | "worker_profile" => OverlayKind::WorkerProfile,
        _ => OverlayKind::ToolGuidance,
    }
}

pub fn vote_lesson_at(path: &Path, id: &str, positive: bool) -> Result<HarnessLesson, String> {
    let mut library = load_library_at(path);
    let Some(entry) = library.lessons.iter_mut().find(|l| l.id == id) else {
        return Err(format!("Lesson '{id}' not found."));
    };
    if positive {
        entry.successes = entry.successes.saturating_add(1);
    } else {
        entry.failures = entry.failures.saturating_add(1);
    }
    entry.updated_at = now_unix();
    let updated = entry.clone();
    save_library_at(path, &library);
    Ok(updated)
}

pub fn prune_lesson_at(path: &Path, id: &str) -> Result<String, String> {
    let mut library = load_library_at(path);
    let before = library.lessons.len();
    library.lessons.retain(|l| l.id != id);
    if library.lessons.len() == before {
        return Err(format!("Lesson '{id}' not found."));
    }
    save_library_at(path, &library);
    Ok(format!("Removed lesson '{id}'."))
}

pub fn add_manual_lesson_at(
    path: &Path,
    kind: &str,
    scope: &str,
    lesson: &str,
    keywords: &[String],
) -> Result<HarnessLesson, String> {
    let clean = lesson.trim();
    if clean.is_empty() {
        return Err("Lesson text is required.".to_string());
    }
    if weakens_security(clean) {
        return Err("Rejected: lesson would weaken safety or approval rules.".to_string());
    }
    let kind = parse_kind(kind);
    let scope = if scope.trim().is_empty() { GENERAL_SCOPE } else { scope.trim() };
    let normalized = normalize_text(clean);
    let mut library = load_library_at(path);
    let now = now_unix();
    let id = lesson_id(&kind, scope, &normalized);
    if let Some(existing) = library.lessons.iter_mut().find(|l| l.id == id) {
        existing.successes = existing.successes.saturating_add(1);
        existing.updated_at = now;
        let out = existing.clone();
        save_library_at(path, &library);
        return Ok(out);
    }
    let entry = HarnessLesson {
        id,
        kind,
        scope: scope.to_string(),
        lesson: clean.chars().take(MAX_LESSON_CHARS).collect(),
        keywords: normalize_keywords(keywords),
        successes: 1,
        failures: 0,
        updated_at: now,
    };
    library.lessons.push(entry.clone());
    save_library_at(path, &library);
    Ok(entry)
}

pub fn format_status(library: &HarnessLibrary) -> String {
    let total = library.lessons.len();
    let positive = library.lessons.iter().filter(|l| l.balance() > 0).count();
    let weak = library.lessons.iter().filter(|l| l.balance() <= 0).count();
    format!("Self-improvement status: {total} lessons ({positive} strong, {weak} need review).")
}

pub fn format_lessons(library: &HarnessLibrary, only_weak: bool) -> String {
    let items: Vec<String> = library
        .lessons
        .iter()
        .filter(|l| !only_weak || l.balance() <= 0)
        .map(|l| {
            format!(
                "- [{}] ({}/{}) +{} -{} : {}",
                l.id, l.kind.tag(), l.scope, l.successes, l.failures, l.lesson
            )
        })
        .collect();
    if items.is_empty() {
        if only_weak {
            "No weak lessons need review.".to_string()
        } else {
            "No lessons recorded yet.".to_string()
        }
    } else {
        items.join("\n")
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}
