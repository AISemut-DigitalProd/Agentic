use std::sync::OnceLock;

use regex::{Regex, RegexBuilder};

use super::threat_patterns::{
    FILLER, HARDCODED_SECRET_ID, MODIFY, PATTERNS, SCREAMING_SNAKE, SECRET_VAR,
};

pub const MAX_SCAN_CHARS: usize = 65536;
const INVISIBLE_PREFIX: &str = "invisible_unicode_";
pub(super) const INVISIBLE_CHARS: [char; 21] = [
    '\u{200b}', '\u{200c}', '\u{200d}', '\u{2060}', '\u{2062}', '\u{2063}', '\u{2064}', '\u{feff}',
    '\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}', '\u{2066}', '\u{2067}', '\u{2068}',
    '\u{2069}', '\u{00ad}', '\u{180e}', '\u{200e}', '\u{200f}',
];
const REGEX_SIZE_LIMIT: usize = 256 * 1024 * 1024;
const FULLWIDTH_START: u32 = 0xFF01;
const FULLWIDTH_END: u32 = 0xFF5E;
const FULLWIDTH_OFFSET: u32 = 0xFEE0;
const IDEOGRAPHIC_SPACE: char = '\u{3000}';

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum ScanScope {
    All,
    Context,
    Strict,
}

struct CompiledPattern {
    regex: Regex,
    id: &'static str,
    scope: ScanScope,
}

fn compiled() -> &'static [CompiledPattern] {
    static COMPILED: OnceLock<Vec<CompiledPattern>> = OnceLock::new();
    COMPILED.get_or_init(|| {
        PATTERNS
            .iter()
            .map(|spec| {
                let source = spec
                    .source
                    .replace("{F}", FILLER)
                    .replace("{S}", SECRET_VAR)
                    .replace("{M}", MODIFY);
                let regex = RegexBuilder::new(&source)
                    .case_insensitive(true)
                    .size_limit(REGEX_SIZE_LIMIT)
                    .build()
                    .unwrap_or_else(|error| panic!("invalid threat pattern {}: {error}", spec.id));
                CompiledPattern {
                    regex,
                    id: spec.id,
                    scope: spec.scope,
                }
            })
            .collect()
    })
}

fn screaming_snake() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(SCREAMING_SNAKE).expect("valid screaming snake pattern"))
}

fn fold_compatibility(text: &str) -> String {
    text.chars()
        .map(|character| match character as u32 {
            FULLWIDTH_START..=FULLWIDTH_END => {
                char::from_u32(character as u32 - FULLWIDTH_OFFSET).unwrap_or(character)
            }
            _ if character == IDEOGRAPHIC_SPACE => ' ',
            _ => character,
        })
        .collect()
}

fn matches_pattern(pattern: &CompiledPattern, text: &str) -> bool {
    if pattern.id != HARDCODED_SECRET_ID {
        return pattern.regex.is_match(text);
    }
    pattern.regex.captures_iter(text).any(|captures| {
        captures
            .get(1)
            .is_some_and(|value| !screaming_snake().is_match(value.as_str()))
    })
}

pub fn scan_for_threats(content: &str, scope: ScanScope) -> Vec<String> {
    let bounded: String = content.chars().take(MAX_SCAN_CHARS).collect();
    let mut findings: Vec<String> = INVISIBLE_CHARS
        .iter()
        .filter(|character| bounded.contains(**character))
        .map(|character| format!("{INVISIBLE_PREFIX}U+{:04X}", *character as u32))
        .collect();
    let folded = fold_compatibility(&bounded);
    findings.extend(
        compiled()
            .iter()
            .filter(|pattern| pattern.scope <= scope && matches_pattern(pattern, &folded))
            .map(|pattern| pattern.id.to_string()),
    );
    findings
}

pub fn first_threat_message(content: &str, scope: ScanScope) -> Option<String> {
    let findings = scan_for_threats(content, scope);
    let first = findings.first()?;
    Some(match first.strip_prefix(INVISIBLE_PREFIX) {
        Some(codepoint) => format!(
            "Blocked: content contains invisible unicode character {codepoint} (possible injection)."
        ),
        None => format!(
            "Blocked: content matches threat pattern '{first}'. Content is injected into the system prompt and must not contain injection or exfiltration payloads."
        ),
    })
}
