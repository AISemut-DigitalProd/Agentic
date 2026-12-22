use serde_json::{Map, Value};

use super::browser_aliases::{browser_alias_action, set_text};
use super::key_alias::key_alias_action;
use super::schema::is_schema_tool;
use crate::marks::mark_action;

pub const ACTION_KEY: &str = "action";
const ORGANIZE_FILES: &str = "organize_files";
const OPERATION_KEY: &str = "op";

pub fn tool_call_to_action(name: &str, arguments: &Value) -> Value {
    let mut map: Map<String, Value> = arguments.as_object().cloned().unwrap_or_default();
    if let Some(marked) = mark_action(name, &map) {
        return Value::Object(marked);
    }
    if let Some(action) = browser_alias_action(name, arguments, &mut map) {
        return action;
    }
    if !is_schema_tool(name)
        && let Some(Value::Object(alias)) = key_alias_action(name)
    {
        map.extend(alias);
        return Value::Object(map);
    }
    if name == ORGANIZE_FILES {
        let operation = arguments[ACTION_KEY].as_str().unwrap_or_default();
        set_text(&mut map, OPERATION_KEY, operation);
    }
    set_text(&mut map, ACTION_KEY, name);
    Value::Object(map)
}
