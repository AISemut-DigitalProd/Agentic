use serde_json::Value;

const HTTPS_PREFIX: &str = "https://";
const URL_PATHS: [&[&str]; 12] = [
    &["image_url"],
    &["result", "image_url"],
    &["result", "url"],
    &["image", "url"],
    &["images", "0", "url"],
    &["images", "0", "image_url"],
    &["output", "url"],
    &["output", "image"],
    &["output"],
    &["url"],
    &["data", "0", "url"],
    &["result", "images", "0", "url"],
];
const URL_LISTS: [&str; 3] = ["output", "images", "image_urls"];
const PROMPT_KEYS: [&str; 2] = ["structured_prompt", "structured_prompt_json"];

pub fn safe_https(text: &str) -> bool {
    text.starts_with(HTTPS_PREFIX)
        && !text
            .chars()
            .any(|c| c.is_whitespace() || c == '"' || c == '<' || c == '>')
}

pub fn extract_image_url(response: &Value) -> Option<String> {
    let direct = URL_PATHS
        .iter()
        .find_map(|path| path_get(response, path).and_then(https_url));
    direct.or_else(|| {
        URL_LISTS
            .iter()
            .filter_map(|key| response.get(*key).and_then(Value::as_array))
            .flatten()
            .find_map(|item| {
                https_url(item)
                    .or_else(|| https_url(&item["url"]))
                    .or_else(|| https_url(&item["image_url"]))
            })
    })
}

pub fn extract_structured_prompt(response: &Value) -> Option<Value> {
    PROMPT_KEYS.iter().find_map(|key| match response.get(*key) {
        Some(Value::Object(map)) => Some(Value::Object(map.clone())),
        Some(Value::String(text)) => match serde_json::from_str::<Value>(text) {
            Ok(Value::Object(map)) => Some(Value::Object(map)),
            _ => None,
        },
        _ => None,
    })
}

fn path_get<'a>(value: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter()
        .try_fold(value, |current, key| match key.parse::<usize>() {
            Ok(index) => current.get(index),
            Err(_) => current.get(*key),
        })
}

fn https_url(value: &Value) -> Option<String> {
    let text = value.as_str()?.trim();
    safe_https(text).then(|| text.to_string())
}
