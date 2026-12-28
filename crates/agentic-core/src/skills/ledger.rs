use std::fs;
use std::path::Path;

use super::library::SkillLibrary;
use super::stats::{Ledger, SkillStats, load_ledger, stats_for};
use crate::checkpoint::unix_seconds;
use crate::diagnostics::{log_ai_error, path_error};
use crate::settings::write_private;

pub const LEDGER_SAVE_STAGE: &str = "skills.ledger";
pub const MAX_LEARNED_NOTES: usize = 10;
pub const MAX_ERROR_CHARS: usize = 400;
const MAX_PITFALLS: usize = 3;

impl SkillLibrary {
    pub fn ledger(&self) -> Ledger {
        load_ledger(self.ledger_path())
    }

    pub fn record_use(&self, name: &str) {
        self.update(name, |stats| {
            stats.uses = stats.uses.saturating_add(1);
            stats.last_used_at = unix_seconds();
        });
    }

    pub fn record_outcome(&self, name: &str, ok: bool) {
        self.update(name, |stats| {
            if ok {
                stats.successes = stats.successes.saturating_add(1);
            } else {
                stats.failures = stats.failures.saturating_add(1);
            }
            stats.last_used_at = unix_seconds();
        });
    }

    pub fn record_note(&self, name: &str, note: &str) {
        self.update(name, |stats| push_note(stats, note));
    }

    pub fn record_failure_lesson(&self, name: &str, lesson: &str) {
        self.update(name, |stats| {
            let lesson = lesson.trim();
            if !lesson.is_empty() {
                stats.last_error = Some(lesson.chars().take(MAX_ERROR_CHARS).collect());
            }
            push_note(stats, lesson);
        });
    }

    pub fn record_revision(&self, name: &str, note: &str) {
        self.update(name, |stats| {
            stats.revisions = stats.revisions.saturating_add(1);
            stats.last_patched_at = unix_seconds();
            push_note(stats, note);
        });
    }

    pub fn pitfalls_summary(&self, name: &str) -> Option<String> {
        let ledger = self.ledger();
        let stats = stats_for(&ledger, name)?;
        let mut lines: Vec<String> = stats
            .last_error
            .iter()
            .filter(|error| !error.trim().is_empty())
            .cloned()
            .collect();
        for note in stats.learned_notes.iter().rev() {
            if lines.len() >= MAX_PITFALLS {
                break;
            }
            if !lines.contains(note) {
                lines.push(note.clone());
            }
        }
        if lines.is_empty() {
            return None;
        }
        let bullets: Vec<String> = lines.iter().map(|line| format!("- {line}")).collect();
        Some(format!(
            "Known pitfalls from past runs:\n{}",
            bullets.join("\n")
        ))
    }

    fn update(&self, name: &str, change: impl FnOnce(&mut SkillStats)) {
        let mut ledger = self.ledger();
        change(ledger.entry(name.to_string()).or_default());
        save_ledger(self.ledger_path(), &ledger);
    }
}

fn push_note(stats: &mut SkillStats, note: &str) {
    let note = note.trim();
    if note.is_empty() || stats.learned_notes.iter().any(|existing| existing == note) {
        return;
    }
    stats.learned_notes.push(note.to_string());
    let overflow = stats.learned_notes.len().saturating_sub(MAX_LEARNED_NOTES);
    stats.learned_notes.drain(0..overflow);
}

pub(super) fn save_ledger(path: &Path, ledger: &Ledger) {
    if let Some(parent) = path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        log_ai_error(LEDGER_SAVE_STAGE, &path_error(path, &error));
    }
    let json = match serde_json::to_string_pretty(ledger) {
        Ok(json) => json,
        Err(error) => {
            log_ai_error(LEDGER_SAVE_STAGE, &path_error(path, &error));
            return;
        }
    };
    if let Err(error) = write_private(path, &json) {
        log_ai_error(LEDGER_SAVE_STAGE, &path_error(path, &error));
    }
}
