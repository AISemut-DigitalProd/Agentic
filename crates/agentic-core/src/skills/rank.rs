use std::collections::HashSet;

use super::header::read_skill_header;
use super::library::{SkillEntry, SkillLibrary};
use super::score::{ledger_bonus, text_score};
use super::stats::{Ledger, load_ledger};

const MIN_TERM_LEN: usize = 3;
const MAX_TERMS: usize = 24;
const DESCRIPTION_CHARS: usize = 150;
const STOP_WORDS: [&str; 14] = [
    "the", "and", "with", "for", "this", "you", "want", "yang", "dan", "untuk", "dengan", "ini",
    "saya", "bisa",
];

impl SkillLibrary {
    pub fn search(&self, query: &str, limit: usize) -> Vec<String> {
        let query = query.trim().to_lowercase();
        let terms = query_terms(&query);
        let ledger = load_ledger(self.ledger_path());
        let mut results: Vec<(i64, String)> = self
            .entries()
            .iter()
            .filter_map(|entry| skill_hit(entry, &query, &terms, &ledger))
            .collect();
        results.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        results
            .into_iter()
            .take(limit)
            .map(|(_, hit)| hit)
            .collect()
    }
}

fn query_terms(query: &str) -> HashSet<String> {
    query
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|term| term.len() >= MIN_TERM_LEN && !STOP_WORDS.contains(term))
        .take(MAX_TERMS)
        .map(str::to_string)
        .collect()
}

fn skill_hit(
    entry: &SkillEntry,
    query: &str,
    terms: &HashSet<String>,
    ledger: &Ledger,
) -> Option<(i64, String)> {
    let header = read_skill_header(&entry.path);
    let score = text_score(&entry.name, &header, query, terms);
    if !query.is_empty() && score <= 0 {
        return None;
    }
    let (bonus, suffix) = ledger_bonus(ledger, &entry.name);
    let description: String = header.description.chars().take(DESCRIPTION_CHARS).collect();
    let line = format!(
        "{} [{}] {}{}",
        entry.name, entry.source, description, suffix
    );
    Some((score + bonus, line))
}
