use serde_json::{Value, json};
use url::Url;

pub const TIDY_TITLE_MAX: usize = 42;
pub const MAX_TOPIC_CHARS: usize = 24;
pub const TOPIC_SYSTEM_PROMPT: &str = "Classify the page into one short topic (<=20 characters), in English. Reply with only the label, no quotes.";
const COUNTER_PASSES: usize = 2;
const SITE_SUFFIX_SEPARATORS: [&str; 4] = [" | ", " — ", " - ", " · "];
const MIN_KEPT_TITLE_BYTES: usize = 12;
const MAX_SITE_SUFFIX_BYTES: usize = 30;
const ELLIPSIS: char = '…';
const WWW_PREFIX: &str = "www.";
const SECOND_LEVEL_LABELS: [&str; 7] = ["co", "com", "net", "org", "ac", "gov", "sch"];
const COUNTRY_CODE_LEN: usize = 2;
const LOCAL_HOSTS: [&str; 2] = ["localhost", "127.0.0.1"];
const WEB_SCHEMES: [&str; 2] = ["http", "https"];
const QUOTE_CHARS: [char; 3] = ['"', '\'', '`'];

pub fn tidy(title: &str, max: usize) -> String {
    let mut text = title.trim().to_string();
    for _ in 0..COUNTER_PASSES {
        text = strip_counter(&text);
    }
    let text = strip_site_suffix(text);
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    truncate(&text, max)
}

fn strip_counter(text: &str) -> String {
    let trimmed = text.trim_start();
    if !trimmed.starts_with(['(', '[']) {
        return trimmed.to_string();
    }
    let Some(end) = trimmed.find([')', ']']) else {
        return trimmed.to_string();
    };
    let inner = &trimmed[1..end];
    if inner.is_empty() || !inner.chars().all(|c| c.is_ascii_digit()) {
        return trimmed.to_string();
    }
    trimmed[end + 1..].trim_start().to_string()
}

fn strip_site_suffix(mut text: String) -> String {
    for separator in SITE_SUFFIX_SEPARATORS {
        let Some(position) = text.rfind(separator) else {
            continue;
        };
        if position >= MIN_KEPT_TITLE_BYTES && text.len() - position <= MAX_SITE_SUFFIX_BYTES {
            text.truncate(position);
            break;
        }
    }
    text
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push(ELLIPSIS);
    out
}

pub fn group_key(host: &str) -> String {
    let host = host.trim_start_matches(WWW_PREFIX);
    let parts: Vec<&str> = host.split('.').collect();
    let count = parts.len();
    if count <= 2 {
        return host.to_string();
    }
    let country_second_level = SECOND_LEVEL_LABELS.contains(&parts[count - 2])
        && parts[count - 1].len() == COUNTRY_CODE_LEN;
    let keep = if country_second_level { 3 } else { 2 };
    parts[count - keep..].join(".")
}

pub fn groupable_host(url: &str) -> Option<String> {
    let parsed = Url::parse(url).ok()?;
    if !WEB_SCHEMES.contains(&parsed.scheme()) {
        return None;
    }
    let host = parsed.host_str()?.to_string();
    (!LOCAL_HOSTS.contains(&host.as_str())).then_some(host)
}

pub fn clean_topic(raw: &str) -> Option<String> {
    let label: String = raw
        .trim()
        .trim_matches(QUOTE_CHARS)
        .trim()
        .chars()
        .take(MAX_TOPIC_CHARS)
        .collect();
    let label = label.trim().to_string();
    (!label.is_empty()).then_some(label)
}

pub fn topic_messages(title: &str, host: &str) -> Vec<Value> {
    vec![
        json!({"role": "system", "content": TOPIC_SYSTEM_PROMPT}),
        json!({"role": "user", "content": format!("Title: {title}\nDomain: {host}")}),
    ]
}
