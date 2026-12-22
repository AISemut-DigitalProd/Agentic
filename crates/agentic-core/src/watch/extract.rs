use regex::Regex;

use crate::net::html_to_text;

const MAX_TARGET_CHARS: usize = 2000;
const ID_PREFIX: char = '#';
const CLASS_PREFIX: char = '.';
const ATTRIBUTE_PREFIX: char = '[';
const VOID_TAGS: [&str; 6] = ["br", "hr", "img", "input", "meta", "link"];

struct Selector {
    tag: Option<String>,
    id: Option<String>,
    class: Option<String>,
    attribute: Option<(String, String)>,
}

pub fn select_text(html: &str, selector: &str) -> Option<String> {
    let parsed = parse_selector(selector.trim())?;
    let (tag, inner_start) = find_open_tag(html, &parsed)?;
    let inner = inner_html(html, &tag, inner_start);
    let text = html_to_text(inner, MAX_TARGET_CHARS);
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn parse_selector(selector: &str) -> Option<Selector> {
    if selector.is_empty() {
        return None;
    }
    if selector.starts_with(ATTRIBUTE_PREFIX) {
        let body = selector.strip_prefix(ATTRIBUTE_PREFIX)?.strip_suffix(']')?;
        let (name, value) = body.split_once('=')?;
        let value = value.trim_matches(['"', '\'']);
        return Some(Selector {
            tag: None,
            id: None,
            class: None,
            attribute: Some((name.to_string(), value.to_string())),
        });
    }
    if let Some(id) = selector.strip_prefix(ID_PREFIX) {
        return Some(Selector {
            tag: None,
            id: Some(id.to_string()),
            class: None,
            attribute: None,
        });
    }
    let (tag, class) = match selector.split_once(CLASS_PREFIX) {
        Some((tag, class)) => (tag, Some(class.to_string())),
        None => (selector, None),
    };
    Some(Selector {
        tag: (!tag.is_empty()).then(|| tag.to_lowercase()),
        id: None,
        class,
        attribute: None,
    })
}

fn find_open_tag(html: &str, selector: &Selector) -> Option<(String, usize)> {
    let open = Regex::new(r"(?is)<([a-z][a-z0-9]*)\b([^>]*)>").ok()?;
    open.captures_iter(html).find_map(|captures| {
        let tag = captures.get(1)?.as_str().to_lowercase();
        let attributes = captures.get(2)?.as_str();
        let matched = matches_selector(selector, &tag, attributes);
        matched.then(|| (tag, captures.get(0).map_or(0, |whole| whole.end())))
    })
}

fn matches_selector(selector: &Selector, tag: &str, attributes: &str) -> bool {
    if selector.tag.as_deref().is_some_and(|wanted| wanted != tag) {
        return false;
    }
    if let Some(id) = &selector.id {
        return attribute_value(attributes, "id").is_some_and(|value| value == *id);
    }
    if let Some((name, expected)) = &selector.attribute {
        return attribute_value(attributes, name).is_some_and(|value| value == *expected);
    }
    match &selector.class {
        Some(class) => attribute_value(attributes, "class")
            .is_some_and(|value| value.split_whitespace().any(|item| item == class)),
        None => true,
    }
}

fn attribute_value(attributes: &str, name: &str) -> Option<String> {
    let pattern = format!(
        r#"(?is)(?:^|\s){}\s*=\s*(?:"([^"]*)"|'([^']*)')"#,
        regex::escape(name)
    );
    let captures = Regex::new(&pattern).ok()?.captures(attributes)?;
    let value = captures.get(1).or_else(|| captures.get(2))?;
    Some(value.as_str().to_string())
}

fn inner_html<'a>(html: &'a str, tag: &str, start: usize) -> &'a str {
    if VOID_TAGS.contains(&tag) {
        return "";
    }
    let tokens = Regex::new(&format!(r"(?i)<(/?){}\b[^>]*>", regex::escape(tag)));
    let Ok(tokens) = tokens else {
        return &html[start..];
    };
    let mut depth = 1usize;
    for token in tokens.captures_iter(&html[start..]) {
        let closing = token.get(1).is_some_and(|slash| !slash.as_str().is_empty());
        depth = if closing { depth - 1 } else { depth + 1 };
        if depth == 0 {
            let end = start + token.get(0).map_or(0, |whole| whole.start());
            return &html[start..end];
        }
    }
    &html[start..]
}
