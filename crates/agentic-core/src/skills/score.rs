use std::collections::HashSet;

use super::header::SkillHeader;
use super::stats::{Ledger, stats_for, success_rate};

pub const EXACT_NAME: i64 = 50;
pub const NAME_CONTAINS: i64 = 12;
pub const TERM_NAME_EXACT: i64 = 6;
pub const TERM_NAME_PREFIX: i64 = 5;
pub const TERM_HEADING_EXACT: i64 = 3;
pub const TERM_HEADING_PREFIX: i64 = 2;
pub const TERM_DESCRIPTION: i64 = 2;
pub const TERM_TAG: i64 = 2;
pub const TERM_BODY: i64 = 1;
pub const HIGH_SUCCESS_BONUS: i64 = 4;
pub const NEEDS_REVIEW_PENALTY: i64 = -3;
const HIGH_SUCCESS_RATE: f32 = 0.7;
const REVIEW_RATE: f32 = 0.5;
const REVIEW_FAILURES: u32 = 2;
const MIN_PREFIX_LEN: usize = 3;
const PERCENT: f32 = 100.0;

pub fn text_score(name: &str, header: &SkillHeader, query: &str, terms: &HashSet<String>) -> i64 {
    let name = name.to_lowercase();
    let description = header.description.to_lowercase();
    let tags = header.tags.join(" ").to_lowercase();
    let headings = header.headings.join(" ").to_lowercase();
    let mut score = name_score(&name, query);
    for term in terms {
        score += tiered(&name, term, TERM_NAME_EXACT, TERM_NAME_PREFIX);
        score += tiered(&headings, term, TERM_HEADING_EXACT, TERM_HEADING_PREFIX);
        score += exact(&description, term, TERM_DESCRIPTION);
        score += exact(&tags, term, TERM_TAG);
        score += exact(&header.body, term, TERM_BODY);
    }
    score
}

pub fn ledger_bonus(ledger: &Ledger, name: &str) -> (i64, String) {
    let Some(stats) = stats_for(ledger, name) else {
        return (0, String::new());
    };
    let rate = success_rate(stats);
    let (mut bonus, mut suffix) = (0, String::new());
    if stats.uses > 0 {
        let percent = (rate * PERCENT).round() as u32;
        suffix.push_str(&format!(" (used {}x, {percent}% ok)", stats.uses));
        if rate >= HIGH_SUCCESS_RATE {
            bonus += HIGH_SUCCESS_BONUS;
        }
    }
    if stats.failures >= REVIEW_FAILURES && rate < REVIEW_RATE {
        suffix.push_str(" [needs-review]");
        bonus += NEEDS_REVIEW_PENALTY;
    }
    (bonus, suffix)
}

fn name_score(name: &str, query: &str) -> i64 {
    if query.is_empty() {
        0
    } else if name == query {
        EXACT_NAME
    } else if name.contains(query) {
        NAME_CONTAINS
    } else {
        0
    }
}

fn tiered(text: &str, term: &str, exact_points: i64, prefix_points: i64) -> i64 {
    if word_exact(text, term) {
        exact_points
    } else if word_prefix(text, term) {
        prefix_points
    } else {
        0
    }
}

fn exact(text: &str, term: &str, points: i64) -> i64 {
    if word_exact(text, term) { points } else { 0 }
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|ch: char| !ch.is_alphanumeric())
        .filter(|word| !word.is_empty())
}

fn word_exact(text: &str, term: &str) -> bool {
    words(text).any(|word| word == term)
}

fn word_prefix(text: &str, term: &str) -> bool {
    term.len() >= MIN_PREFIX_LEN && words(text).any(|word| word.starts_with(term))
}
