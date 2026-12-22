use std::sync::OnceLock;

use regex::Regex;

const REFERENCE_PATTERN: &str = r#"@(?:(diff|staged)\b|(file|folder|url):(`[^`\n]+`(?::\d+(?:-\d+)?)?|"[^"\n]+"(?::\d+(?:-\d+)?)?|'[^'\n]+'(?::\d+(?:-\d+)?)?|\S+))"#;
const FILE_RANGE_PATTERN: &str = r"^(.+?):(\d+)(?:-(\d+))?$";
const TRAILING_PUNCTUATION: [char; 5] = [',', '.', ';', '!', '?'];
const WRAPPERS: [char; 3] = ['`', '"', '\''];
const CLOSER_PAIRS: [(char, char); 3] = [(')', '('), (']', '['), ('}', '{')];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefKind {
    File,
    Folder,
    Diff,
    Staged,
    Url,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub raw: String,
    pub kind: RefKind,
    pub value: String,
    pub line_range: Option<(usize, usize)>,
}

fn reference_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(REFERENCE_PATTERN).expect("reference pattern is valid"))
}

fn range_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(FILE_RANGE_PATTERN).expect("range pattern is valid"))
}

fn has_valid_prefix(message: &str, start: usize) -> bool {
    message[..start]
        .chars()
        .next_back()
        .is_none_or(|previous| !(previous.is_alphanumeric() || previous == '_' || previous == '/'))
}

fn strip_trailing(value: &str) -> &str {
    let mut stripped = value.trim_end_matches(TRAILING_PUNCTUATION);
    while let Some(last) = stripped.chars().next_back() {
        let Some((_, opener)) = CLOSER_PAIRS.iter().find(|(closer, _)| *closer == last) else {
            break;
        };
        if stripped.matches(last).count() <= stripped.matches(*opener).count() {
            break;
        }
        stripped = &stripped[..stripped.len() - last.len_utf8()];
    }
    stripped
}

fn strip_wrappers(value: &str) -> &str {
    let mut chars = value.chars();
    match (chars.next(), chars.next_back()) {
        (Some(first), Some(last))
            if first == last && WRAPPERS.contains(&first) && value.len() > 1 =>
        {
            &value[first.len_utf8()..value.len() - last.len_utf8()]
        }
        _ => value,
    }
}

fn split_file_value(value: &str) -> (String, Option<(usize, usize)>) {
    let Some(captures) = range_regex().captures(value) else {
        return (strip_wrappers(value).to_string(), None);
    };
    let start: usize = captures[2].parse().unwrap_or(1);
    let end = captures
        .get(3)
        .and_then(|end| end.as_str().parse().ok())
        .unwrap_or(start);
    (strip_wrappers(&captures[1]).to_string(), Some((start, end)))
}

fn build_reference(kind: RefKind, raw: &str, value: &str) -> Reference {
    if kind != RefKind::File {
        return Reference {
            raw: raw.to_string(),
            kind,
            value: strip_wrappers(value).to_string(),
            line_range: None,
        };
    }
    let (path, line_range) = split_file_value(value);
    Reference {
        raw: raw.to_string(),
        kind,
        value: path,
        line_range,
    }
}

pub fn parse_references(message: &str) -> Vec<Reference> {
    reference_regex()
        .captures_iter(message)
        .filter_map(|captures| {
            let whole = captures.get(0)?;
            if !has_valid_prefix(message, whole.start()) {
                return None;
            }
            if let Some(simple) = captures.get(1) {
                let kind = match simple.as_str() {
                    "diff" => RefKind::Diff,
                    _ => RefKind::Staged,
                };
                return Some(build_reference(kind, whole.as_str(), ""));
            }
            let kind = match &captures[2] {
                "file" => RefKind::File,
                "folder" => RefKind::Folder,
                _ => RefKind::Url,
            };
            let value = strip_trailing(&captures[3]);
            let raw = format!("@{}:{}", &captures[2], value);
            Some(build_reference(kind, &raw, value))
        })
        .collect()
}
