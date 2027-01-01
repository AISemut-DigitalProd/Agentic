use url::{Url, form_urlencoded};

pub const DEFAULT_SEARCH_TEMPLATE: &str = "https://duckduckgo.com/?q={}";

pub const SEARCH_SHORTCUTS: &[(&str, &str)] = &[
    ("@g", "https://www.google.com/search?q={}"),
    ("!g", "https://www.google.com/search?q={}"),
    ("@ddg", "https://duckduckgo.com/?q={}"),
    ("!ddg", "https://duckduckgo.com/?q={}"),
    ("@yt", "https://www.youtube.com/results?search_query={}"),
    ("!yt", "https://www.youtube.com/results?search_query={}"),
    ("@gh", "https://github.com/search?q={}"),
    ("!gh", "https://github.com/search?q={}"),
    ("@w", "https://en.wikipedia.org/wiki/Special:Search?search={}"),
    ("!w", "https://en.wikipedia.org/wiki/Special:Search?search={}"),
    ("@so", "https://stackoverflow.com/search?q={}"),
    ("!so", "https://stackoverflow.com/search?q={}"),
    ("@r", "https://www.reddit.com/search/?q={}"),
    ("!r", "https://www.reddit.com/search/?q={}"),
    ("@cr", "https://crates.io/search?q={}"),
    ("@npm", "https://www.npmjs.com/search?q={}"),
    ("@mdn", "https://developer.mozilla.org/en-US/search?q={}"),
];

pub fn resolve_search_shortcut(input: &str) -> Option<String> {
    let trimmed = input.trim();
    let (prefix, query) = trimmed.split_once(char::is_whitespace)?;
    let query = query.trim();
    if query.is_empty() {
        return None;
    }
    let key = prefix.to_ascii_lowercase();
    let (_, template) = SEARCH_SHORTCUTS.iter().find(|(k, _)| *k == key)?;
    let encoded: String = form_urlencoded::byte_serialize(query.as_bytes()).collect();
    Some(template.replace("{}", &encoded))
}

pub fn normalize_browser_input(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(url) = resolve_search_shortcut(trimmed) {
        return Some(url);
    }
    if let Ok(parsed) = Url::parse(trimmed) {
        if matches!(parsed.scheme(), "http" | "https" | "about") {
            return Some(parsed.to_string());
        }
    }
    if is_local_host(trimmed) {
        return Some(format!("http://{trimmed}"));
    }
    if looks_like_domain(trimmed) {
        return Some(format!("https://{trimmed}"));
    }
    let encoded: String = form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
    Some(DEFAULT_SEARCH_TEMPLATE.replace("{}", &encoded))
}

fn is_local_host(input: &str) -> bool {
    let lower = input.to_ascii_lowercase();
    for host in ["localhost", "127.0.0.1", "[::1]"] {
        if let Some(rest) = lower.strip_prefix(host) {
            if rest.is_empty() || rest.starts_with([':', '/', '?', '#']) {
                return true;
            }
        }
    }
    false
}

fn looks_like_domain(input: &str) -> bool {
    if input.chars().any(char::is_whitespace) {
        return false;
    }
    let host = input.split(['/', '?', '#']).next().unwrap_or_default();
    let host = host.split(':').next().unwrap_or_default();
    let Some((_, tld)) = host.rsplit_once('.') else {
        return false;
    };
    !host.starts_with('.')
        && !host.contains("..")
        && tld.len() >= 2
        && tld.chars().all(|c| c.is_ascii_alphabetic())
}
