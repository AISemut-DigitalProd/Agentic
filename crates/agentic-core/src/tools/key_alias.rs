use serde_json::{Value, json};

const COMBO_SEPARATOR: char = '+';
const NAMED_KEYS: [(&str, &str); 22] = [
    ("enter", "Enter"),
    ("return", "Enter"),
    ("tab", "Tab"),
    ("escape", "Escape"),
    ("esc", "Escape"),
    ("backspace", "Backspace"),
    ("delete", "Delete"),
    ("space", " "),
    ("arrowup", "ArrowUp"),
    ("arrowdown", "ArrowDown"),
    ("arrowleft", "ArrowLeft"),
    ("arrowright", "ArrowRight"),
    ("up", "ArrowUp"),
    ("down", "ArrowDown"),
    ("left", "ArrowLeft"),
    ("right", "ArrowRight"),
    ("pageup", "PageUp"),
    ("pagedown", "PageDown"),
    ("home", "Home"),
    ("end", "End"),
    ("page_up", "PageUp"),
    ("page_down", "PageDown"),
];
const MODIFIERS: [&str; 9] = [
    "ctrl", "control", "cmd", "command", "meta", "alt", "option", "shift", "super",
];

pub fn key_alias_action(name: &str) -> Option<Value> {
    let lower = name.trim().to_ascii_lowercase();
    if let Some((_, key)) = NAMED_KEYS.iter().find(|(alias, _)| *alias == lower) {
        return Some(json!({"action": "press", "key": key}));
    }
    if is_single_key(&lower) {
        return Some(json!({"action": "press", "key": lower}));
    }
    if is_combo(&lower) {
        return Some(json!({"action": "shortcut", "keys": lower}));
    }
    None
}

fn is_single_key(name: &str) -> bool {
    let mut chars = name.chars();
    matches!((chars.next(), chars.next()), (Some(c), None) if c.is_ascii_alphanumeric())
}

fn is_combo(name: &str) -> bool {
    let parts: Vec<&str> = name.split(COMBO_SEPARATOR).map(str::trim).collect();
    let Some((last, modifiers)) = parts.split_last() else {
        return false;
    };
    !modifiers.is_empty()
        && modifiers.iter().all(|part| MODIFIERS.contains(part))
        && (is_single_key(last) || NAMED_KEYS.iter().any(|(alias, _)| alias == last))
}
