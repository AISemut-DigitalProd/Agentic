use super::condition::WatchCondition;
use super::limits::UNKNOWN_CONDITION;
use super::number::parse_number;

const CHANGE_WORDS: [&str; 6] = [
    "berubah", "ganti", "berganti", "changed", "change", "updated",
];
const BELOW_WORDS: [&str; 7] = [
    "di bawah",
    "dibawah",
    "kurang dari",
    "lebih murah dari",
    "below",
    "under",
    "less than",
];
const ABOVE_WORDS: [&str; 6] = [
    "di atas",
    "diatas",
    "lebih dari",
    "above",
    "over",
    "more than",
];
const CONTAINS_WORDS: [&str; 5] = ["mengandung", "memuat", "ada kata", "contains", "mentions"];
const QUOTE_CHARS: [char; 4] = ['"', '\'', '“', '”'];

pub fn parse_condition(text: &str) -> Result<WatchCondition, String> {
    let lowered = text.trim().to_lowercase();
    if let Some(condition) = threshold_condition(&lowered) {
        return Ok(condition);
    }
    if let Some(condition) = contains_condition(text.trim(), &lowered) {
        return Ok(condition);
    }
    if mentions_any(&lowered, &CHANGE_WORDS) {
        return Ok(WatchCondition::TextChanged);
    }
    Err(UNKNOWN_CONDITION.into())
}

fn mentions_any(lowered: &str, words: &[&str]) -> bool {
    words.iter().any(|word| lowered.contains(word))
}

fn threshold_condition(lowered: &str) -> Option<WatchCondition> {
    let limit = parse_number(lowered)?;
    if mentions_any(lowered, &BELOW_WORDS) {
        return Some(WatchCondition::NumberBelow(limit));
    }
    mentions_any(lowered, &ABOVE_WORDS).then_some(WatchCondition::NumberAbove(limit))
}

fn contains_condition(original: &str, lowered: &str) -> Option<WatchCondition> {
    let word = CONTAINS_WORDS
        .iter()
        .find(|word| lowered.contains(**word))?;
    let start = lowered.find(word)? + word.len();
    let needle = original.get(start..)?.trim().trim_matches(QUOTE_CHARS);
    (!needle.is_empty()).then(|| WatchCondition::TextContains(needle.to_string()))
}
