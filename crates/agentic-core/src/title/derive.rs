pub const MAX_DERIVED_TITLE_CHARS: usize = 48;
pub const MAX_TITLE_INPUT_CHARS: usize = 1000;
const ELLIPSIS: &str = "…";
const TRAILING_PUNCTUATION: &[char] = &[' ', ',', '.', ';', ':', '—', '-'];
const TITLE_PREFIX: &str = "title:";
const QUOTES: &[char] = &['"', '\'', '`', '“', '”', '‘', '’'];
const MACHINE_OPENERS: &[&str] = &["[", "<", "/"];

pub fn is_titleable(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return false;
    }
    !MACHINE_OPENERS
        .iter()
        .any(|opener| trimmed.starts_with(opener))
}

pub fn derive_title(text: &str) -> Option<String> {
    if !is_titleable(text) {
        return None;
    }
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    let collapsed = line.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() <= MAX_DERIVED_TITLE_CHARS {
        return non_empty(collapsed);
    }
    let cut: String = collapsed.chars().take(MAX_DERIVED_TITLE_CHARS).collect();
    let trimmed = cut_at_word(&cut);
    let base = trimmed.trim_end_matches(TRAILING_PUNCTUATION);
    non_empty(format!("{base}{ELLIPSIS}")).filter(|_| !base.is_empty())
}

fn cut_at_word(cut: &str) -> &str {
    match cut.rfind(' ') {
        Some(index) if cut[..index].chars().count() > MAX_DERIVED_TITLE_CHARS / 2 => &cut[..index],
        _ => cut,
    }
}

fn non_empty(value: String) -> Option<String> {
    Some(value).filter(|text| !text.is_empty())
}

pub fn clean_llm_title(raw: &str) -> Option<String> {
    let first_line = raw.lines().map(str::trim).find(|line| !line.is_empty())?;
    let without_prefix = strip_prefix_ignore_case(first_line, TITLE_PREFIX);
    let unquoted = without_prefix.trim().trim_matches(QUOTES).trim();
    non_empty(unquoted.to_string())
}

fn strip_prefix_ignore_case<'a>(text: &'a str, prefix: &str) -> &'a str {
    match text.get(..prefix.len()) {
        Some(head) if head.eq_ignore_ascii_case(prefix) => &text[prefix.len()..],
        _ => text,
    }
}
