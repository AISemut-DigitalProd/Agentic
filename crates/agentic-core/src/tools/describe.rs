use serde_json::Value;

const DESCRIBE_KEYS: [&str; 22] = [
    "ref", "selector", "text", "keys", "key", "url", "x", "y", "to_x", "to_y", "dy", "path",
    "from", "to", "command", "language", "code", "query", "server", "tool", "name", "task",
];
const DESCRIBE_VALUE_CHARS: usize = 60;
const ELLIPSIS: &str = "…";

pub fn describe_action(action: &Value) -> String {
    let mut parts: Vec<String> = Vec::new();
    for key in DESCRIBE_KEYS {
        if let Some(value) = action.get(key) {
            let text = value
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| value.to_string());
            parts.push(format!("{key}={}", shorten(&text)));
        }
    }
    if let Some(steps) = action.get("steps").and_then(Value::as_array) {
        parts.push(format!("steps={}", steps.len()));
    }
    parts.join(" ")
}

fn shorten(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() > DESCRIBE_VALUE_CHARS {
        text.chars().take(DESCRIBE_VALUE_CHARS).collect::<String>() + ELLIPSIS
    } else {
        text
    }
}
