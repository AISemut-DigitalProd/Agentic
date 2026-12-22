use std::sync::OnceLock;

use regex::Regex;

const TOKEN_PATTERN: &str = r"<[^>]*>|[^<]+";
const ATTRIBUTE_PATTERN: &str = r#"([\w:.-]+)\s*=\s*"([^"]*)""#;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XmlEvent {
    Open { name: String, attributes: String },
    Close { name: String },
    Text(String),
}

fn token_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(TOKEN_PATTERN).expect("valid token pattern"))
}

fn attribute_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(ATTRIBUTE_PATTERN).expect("valid attribute pattern"))
}

pub fn attribute(attributes: &str, key: &str) -> Option<String> {
    attribute_regex()
        .captures_iter(attributes)
        .find(|captures| &captures[1] == key)
        .map(|captures| decode_entities(&captures[2]))
}

pub fn decode_entities(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn parse_tag(tag: &str) -> Vec<XmlEvent> {
    let inner = tag.trim_start_matches('<').trim_end_matches('>');
    if inner.starts_with('?') || inner.starts_with('!') {
        return Vec::new();
    }
    if let Some(name) = inner.strip_prefix('/') {
        return vec![XmlEvent::Close {
            name: name.trim().to_string(),
        }];
    }
    let self_closing = inner.ends_with('/');
    let body = inner.trim_end_matches('/');
    let (name, attributes) = body.split_once(char::is_whitespace).unwrap_or((body, ""));
    let mut events = vec![XmlEvent::Open {
        name: name.to_string(),
        attributes: attributes.to_string(),
    }];
    if self_closing {
        events.push(XmlEvent::Close {
            name: name.to_string(),
        });
    }
    events
}

pub fn tokenize(xml: &str) -> Vec<XmlEvent> {
    token_regex()
        .find_iter(xml)
        .flat_map(|token| {
            let raw = token.as_str();
            if raw.starts_with('<') {
                parse_tag(raw)
            } else {
                vec![XmlEvent::Text(decode_entities(raw))]
            }
        })
        .collect()
}
