use std::sync::OnceLock;

use regex::Regex;

const NUMBER_PATTERN: &str = r"\d[\d.,]*";
const THOUSANDS_GROUP_DIGITS: usize = 3;
const DOT: char = '.';
const COMMA: char = ',';

fn number_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(NUMBER_PATTERN).expect("valid number pattern"))
}

pub fn parse_number(text: &str) -> Option<f64> {
    let token = number_regex()
        .find(text)?
        .as_str()
        .trim_end_matches([DOT, COMMA]);
    normalize(token).parse().ok()
}

fn normalize(token: &str) -> String {
    match (token.rfind(DOT), token.rfind(COMMA)) {
        (Some(dot), Some(comma)) => with_decimal_at(token, dot.max(comma)),
        (Some(position), None) => single_kind(token, DOT, position),
        (None, Some(position)) => single_kind(token, COMMA, position),
        (None, None) => token.to_string(),
    }
}

fn single_kind(token: &str, separator: char, last: usize) -> String {
    let repeated = token.matches(separator).count() > 1;
    let group_len = token.len() - last - 1;
    if repeated || group_len == THOUSANDS_GROUP_DIGITS {
        return strip_separators(token);
    }
    with_decimal_at(token, last)
}

fn with_decimal_at(token: &str, decimal: usize) -> String {
    let whole = strip_separators(&token[..decimal]);
    let fraction = strip_separators(&token[decimal + 1..]);
    format!("{whole}.{fraction}")
}

fn strip_separators(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}
