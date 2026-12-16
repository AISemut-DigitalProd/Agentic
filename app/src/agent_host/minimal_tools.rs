use serde_json::{Value, json};

pub fn minimal_tools() -> Vec<Value> {
    vec![
        tool(
            "navigate",
            "Navigate the active tab to a URL.",
            json!({"url": {"type": "string"}}),
            &["url"],
        ),
        tool(
            "done",
            "Finish the task and present the final summary to the user.",
            json!({"summary": {"type": "string"}}),
            &["summary"],
        ),
    ]
}

fn tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    json!({
        "type": "function",
        "function": {
            "name": name,
            "description": description,
            "parameters": {
                "type": "object",
                "properties": properties,
                "required": required,
                "additionalProperties": true
            }
        }
    })
}
