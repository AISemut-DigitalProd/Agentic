use serde_json::{Map, Value};

pub const MARK_ACTIONS: [&str; 3] = ["click_mark", "type_mark", "hover_mark"];
pub const MARK_KEY: &str = "mark";
pub const SNAPSHOT_KEY: &str = "snapshot";
const ACTION_KEY: &str = "action";
const SELECTOR_KEY: &str = "selector";
const MARK_ATTRIBUTE: &str = "data-agentic-mark";
pub const MARK_SELECTOR_PREFIX: &str = "[data-agentic-mark=";

pub fn mark_action(name: &str, args: &Map<String, Value>) -> Option<Map<String, Value>> {
    let base = base_action(name)?;
    let number = mark_number(args)?;
    let mut mapped = args.clone();
    mapped.insert(ACTION_KEY.into(), Value::String(base.into()));
    mapped.insert(
        SELECTOR_KEY.into(),
        Value::String(format!("[{MARK_ATTRIBUTE}=\"{number}\"]")),
    );
    Some(mapped)
}

fn base_action(name: &str) -> Option<&'static str> {
    match name {
        "click_mark" => Some("click"),
        "type_mark" => Some("type"),
        "hover_mark" => Some("hover"),
        _ => None,
    }
}

pub fn mark_number(args: &Map<String, Value>) -> Option<u32> {
    let value = args.get(MARK_KEY)?;
    let number = value
        .as_u64()
        .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()))?;
    u32::try_from(number).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn args(value: Value) -> Map<String, Value> {
        value.as_object().cloned().unwrap()
    }

    #[test]
    fn maps_click_mark_to_selector_click() {
        let mapped = mark_action("click_mark", &args(json!({"mark": 14, "snapshot": 2}))).unwrap();
        assert_eq!(mapped["action"], "click");
        assert_eq!(mapped["selector"], "[data-agentic-mark=\"14\"]");
        assert_eq!(mapped["snapshot"], 2);
    }

    #[test]
    fn maps_type_and_hover() {
        let typed = mark_action("type_mark", &args(json!({"mark": "3", "text": "hi"}))).unwrap();
        assert_eq!(typed["action"], "type");
        assert_eq!(typed["text"], "hi");
        let hover = mark_action("hover_mark", &args(json!({"mark": 1}))).unwrap();
        assert_eq!(hover["action"], "hover");
    }

    #[test]
    fn ignores_other_tools_and_missing_mark() {
        assert!(mark_action("click", &args(json!({"mark": 1}))).is_none());
        assert!(mark_action("click_mark", &args(json!({}))).is_none());
    }
}
