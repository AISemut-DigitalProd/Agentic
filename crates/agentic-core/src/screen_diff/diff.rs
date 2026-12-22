use std::collections::HashMap;

use super::snapshot::ScreenSnapshot;
use crate::marks::{Mark, shorten};

pub const NO_CHANGE: &str = "tidak ada perubahan";
const MAX_CHANGE_LINES: usize = 12;
const MAX_TEXT_LINES: usize = 4;
const MAX_TEXT_CHARS: usize = 80;
const MAX_LABEL_CHARS: usize = 60;
const ENABLED_WORD: &str = "aktif";
const DISABLED_WORD: &str = "nonaktif";
const ROLE_WORDS: [(&str, &str); 4] = [
    ("button", "tombol"),
    ("link", "tautan"),
    ("textbox", "kolom"),
    ("input", "kolom"),
];

pub fn describe_change(before: &ScreenSnapshot, after: &ScreenSnapshot) -> String {
    let mut lines = Vec::new();
    lines.extend(url_lines(before, after));
    lines.extend(dialog_lines(before, after));
    lines.extend(mark_lines(&before.marks, &after.marks));
    lines.extend(text_lines(before, after));
    if lines.is_empty() {
        return NO_CHANGE.to_string();
    }
    cap(lines).join("\n")
}

fn url_lines(before: &ScreenSnapshot, after: &ScreenSnapshot) -> Option<String> {
    if before.url == after.url {
        return None;
    }
    Some(format!("~ url {} -> {}", before.url, after.url))
}

fn dialog_lines(before: &ScreenSnapshot, after: &ScreenSnapshot) -> Vec<String> {
    if before.dialog == after.dialog {
        return Vec::new();
    }
    let mut lines = Vec::new();
    if let Some(title) = &before.dialog {
        lines.push(format!("- dialog \"{}\"", shorten(title, MAX_LABEL_CHARS)));
    }
    if let Some(title) = &after.dialog {
        lines.push(format!("+ dialog \"{}\"", shorten(title, MAX_LABEL_CHARS)));
    }
    lines
}

fn mark_key(mark: &Mark) -> (String, String) {
    (mark.role.clone(), mark.label.clone())
}

fn mark_lines(before: &[Mark], after: &[Mark]) -> Vec<String> {
    let old: HashMap<_, _> = before.iter().map(|m| (mark_key(m), m.disabled)).collect();
    let new: HashMap<_, _> = after.iter().map(|m| (mark_key(m), m.disabled)).collect();
    let mut lines = Vec::new();
    for mark in before.iter().filter(|m| !new.contains_key(&mark_key(m))) {
        lines.push(format!("- {}", describe_mark(mark)));
    }
    for mark in after {
        match old.get(&mark_key(mark)) {
            None => lines.push(format!("+ {}", describe_mark(mark))),
            Some(&was_disabled) if was_disabled != mark.disabled => {
                let state = if mark.disabled {
                    DISABLED_WORD
                } else {
                    ENABLED_WORD
                };
                lines.push(format!("~ {} {state}", describe_mark(mark)));
            }
            Some(_) => {}
        }
    }
    lines
}

fn describe_mark(mark: &Mark) -> String {
    format!(
        "{} \"{}\"",
        role_word(&mark.role),
        shorten(&mark.label, MAX_LABEL_CHARS)
    )
}

fn role_word(role: &str) -> &str {
    ROLE_WORDS
        .iter()
        .find(|(english, _)| *english == role)
        .map_or(role, |(_, indonesian)| indonesian)
}

fn text_lines(before: &ScreenSnapshot, after: &ScreenSnapshot) -> Vec<String> {
    let removed = before
        .text_lines
        .iter()
        .filter(|line| !after.text_lines.contains(line))
        .map(|line| ("-", line));
    let added = after
        .text_lines
        .iter()
        .filter(|line| !before.text_lines.contains(line))
        .map(|line| ("+", line));
    removed
        .chain(added)
        .take(MAX_TEXT_LINES)
        .map(|(sign, line)| format!("{sign} teks \"{}\"", shorten(line, MAX_TEXT_CHARS)))
        .collect()
}

fn cap(mut lines: Vec<String>) -> Vec<String> {
    if lines.len() <= MAX_CHANGE_LINES {
        return lines;
    }
    let hidden = lines.len() - MAX_CHANGE_LINES;
    lines.truncate(MAX_CHANGE_LINES);
    lines.push(format!("... +{hidden} perubahan lain"));
    lines
}
