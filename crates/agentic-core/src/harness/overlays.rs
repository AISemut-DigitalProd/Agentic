use super::lesson::{HarnessLesson, HarnessLibrary};

pub const OVERLAY_LIMIT: usize = 4;
const DEAD_LESSON_FAILURES: u32 = 3;
const KEYWORD_WEIGHT: usize = 2;
const GENERAL_SCOPE: &str = "general";
const OVERLAY_HEADER: &str = "[HARNESS OVERLAYS]";

pub fn select_overlays(library: &HarnessLibrary, task: &str, limit: usize) -> Vec<HarnessLesson> {
    if limit == 0 {
        return Vec::new();
    }
    let task = task.to_lowercase();
    let mut scored: Vec<(i64, &HarnessLesson)> = library
        .lessons
        .iter()
        .filter(|lesson| !is_dead(lesson))
        .filter_map(|lesson| relevance(lesson, &task).map(|score| (score, lesson)))
        .collect();
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.updated_at.cmp(&a.1.updated_at))
            .then_with(|| a.1.id.cmp(&b.1.id))
    });
    scored
        .into_iter()
        .take(limit)
        .map(|(_, lesson)| lesson.clone())
        .collect()
}

pub fn format_selected_overlays(lessons: &[HarnessLesson]) -> String {
    if lessons.is_empty() {
        return String::new();
    }
    let mut out = String::from(OVERLAY_HEADER);
    for lesson in lessons {
        out.push_str(&format!(
            "\n- [{}/{}] {}",
            lesson.kind.tag(),
            lesson.scope,
            lesson.lesson
        ));
    }
    out
}

fn is_dead(lesson: &HarnessLesson) -> bool {
    lesson.failures >= DEAD_LESSON_FAILURES && lesson.successes == 0
}

fn relevance(lesson: &HarnessLesson, task: &str) -> Option<i64> {
    let hits = lesson
        .keywords
        .iter()
        .filter(|keyword| !keyword.is_empty() && task.contains(keyword.as_str()))
        .count();
    let scope = lesson.scope.to_lowercase();
    let scope_hit =
        usize::from(!scope.is_empty() && scope != GENERAL_SCOPE && task.contains(&scope));
    let score = i64::try_from(hits * KEYWORD_WEIGHT + scope_hit).unwrap_or(i64::MAX);
    if score == 0 {
        return None;
    }
    Some(score + i64::from(lesson.successes > lesson.failures))
}
