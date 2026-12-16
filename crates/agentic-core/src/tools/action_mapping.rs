use serde_json::{Map, Value};

use super::browser_aliases::{browser_alias_action, set_text};

pub const ACTION_KEY: &str = "action";
const ORGANIZE_FILES: &str = "organize_files";
const OPERATION_KEY: &str = "op";

pub fn tool_call_to_action(name: &str, arguments: &Value) -> Value {
    let mut map: Map<String, Value> = arguments.as_object().cloned().unwrap_or_default();
    if let Some(action) = browser_alias_action(name, arguments, &mut map) {
        return action;
    }
    if name == ORGANIZE_FILES {
        let operation = arguments[ACTION_KEY].as_str().unwrap_or_default();
        set_text(&mut map, OPERATION_KEY, operation);
    }
    set_text(&mut map, ACTION_KEY, name);
    Value::Object(map)
}
