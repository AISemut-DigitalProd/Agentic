use serde_json::{Map, Value};

use super::action_mapping::ACTION_KEY;

pub const SCROLL_STEP_PX: i64 = 700;
pub const DEFAULT_WAIT_MS: u64 = 10_000;
pub const NETWORK_IDLE_CAP_MS: u64 = 3_000;

const NETWORK_IDLE: &str = "networkidle";
const SCROLL_UP: &str = "up";

pub fn set_text(map: &mut Map<String, Value>, key: &str, value: &str) {
    map.insert(key.into(), Value::String(value.into()));
}

pub fn browser_alias_action(
    name: &str,
    arguments: &Value,
    map: &mut Map<String, Value>,
) -> Option<Value> {
    let renamed = match name {
        "browser_navigate" => "navigate",
        "browser_screenshot" => "screenshot",
        "browser_get_diagnostics" => "browser_diagnostics",
        "browser_inspect_page" => "inspect_page",
        "browser_evaluate_js" => return Some(evaluate_js(arguments, map)),
        "browser_wait" => return Some(wait(arguments, map)),
        "browser_interact" => return Some(interact(arguments, map)),
        _ => return None,
    };
    set_text(map, ACTION_KEY, renamed);
    Some(Value::Object(map.clone()))
}

fn evaluate_js(arguments: &Value, map: &mut Map<String, Value>) -> Value {
    set_text(map, ACTION_KEY, "eval_js");
    if let Some(script) = arguments.get("script").cloned() {
        map.insert("code".into(), script);
    }
    Value::Object(map.clone())
}

fn wait(arguments: &Value, map: &mut Map<String, Value>) -> Value {
    let network_idle = arguments["condition"].as_str() == Some(NETWORK_IDLE);
    let target = arguments["target"].as_str().unwrap_or_default();
    let timeout = arguments["timeout_ms"].as_u64().unwrap_or(DEFAULT_WAIT_MS);
    let (action, wait_ms) = if network_idle {
        ("wait_for", timeout.min(NETWORK_IDLE_CAP_MS))
    } else {
        ("wait_selector", timeout)
    };
    set_text(map, ACTION_KEY, action);
    set_text(map, "selector", target);
    set_text(map, "text", target);
    map.insert("ms".into(), wait_ms.into());
    Value::Object(map.clone())
}

fn interact(arguments: &Value, map: &mut Map<String, Value>) -> Value {
    let selector = map
        .get("selector_or_id")
        .or_else(|| map.get("selector"))
        .cloned()
        .unwrap_or_else(|| Value::String(String::new()));
    let value = arguments["value"].as_str().unwrap_or_default();
    match arguments[ACTION_KEY].as_str().unwrap_or("click") {
        "type" => typed(map, value, false),
        "clear_and_type" => typed(map, value, true),
        "press_key" => {
            set_text(map, ACTION_KEY, "press");
            set_text(map, "key", value);
        }
        "scroll" => {
            set_text(map, ACTION_KEY, "scroll");
            let dy = if value == SCROLL_UP {
                -SCROLL_STEP_PX
            } else {
                SCROLL_STEP_PX
            };
            map.insert("dy".into(), dy.into());
        }
        "select" => {
            set_text(map, ACTION_KEY, "select");
            set_text(map, "text", value);
        }
        "hover" => set_text(map, ACTION_KEY, "hover"),
        _ => set_text(map, ACTION_KEY, "click"),
    }
    map.insert("selector".into(), selector);
    map.remove("selector_or_id");
    map.remove("value");
    Value::Object(map.clone())
}

fn typed(map: &mut Map<String, Value>, value: &str, clear: bool) {
    set_text(map, ACTION_KEY, "type");
    set_text(map, "text", value);
    map.insert("clear".into(), Value::Bool(clear));
}
