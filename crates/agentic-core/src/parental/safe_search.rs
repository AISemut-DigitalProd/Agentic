use url::Url;

use super::categories::host_matches;

struct SafeSearchRule {
    host: &'static str,
    key: &'static str,
    value: &'static str,
}

const RULES: [SafeSearchRule; 6] = [
    SafeSearchRule {
        host: "google.com",
        key: "safe",
        value: "active",
    },
    SafeSearchRule {
        host: "bing.com",
        key: "adlt",
        value: "strict",
    },
    SafeSearchRule {
        host: "duckduckgo.com",
        key: "kp",
        value: "1",
    },
    SafeSearchRule {
        host: "search.yahoo.com",
        key: "vm",
        value: "r",
    },
    SafeSearchRule {
        host: "yandex.com",
        key: "family",
        value: "yes",
    },
    SafeSearchRule {
        host: "ecosia.org",
        key: "safesearch",
        value: "1",
    },
];

pub fn force_safe_search(url: &str) -> String {
    let Ok(mut parsed) = Url::parse(url) else {
        return url.to_string();
    };
    let Some(host) = parsed.host_str().map(str::to_ascii_lowercase) else {
        return url.to_string();
    };
    let Some(rule) = RULES.iter().find(|rule| host_matches(&host, rule.host)) else {
        return url.to_string();
    };
    let kept: Vec<(String, String)> = parsed
        .query_pairs()
        .filter(|(key, _)| key != rule.key)
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    parsed
        .query_pairs_mut()
        .clear()
        .extend_pairs(kept)
        .append_pair(rule.key, rule.value);
    parsed.into()
}
