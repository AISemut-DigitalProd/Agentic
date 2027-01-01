use serde_json::{Value, json};

use super::cache_marks::{wants_cache_marks, with_cache_marks, with_tool_cache_mark};
use super::model_spec::ModelSpec;
use super::reasoning::reasoning_effort;

pub const TEMPERATURE: f64 = 0.2;
pub const TOOL_CHOICE_AUTO: &str = "auto";

pub fn build_payload(
    spec: &ModelSpec,
    messages: &[Value],
    tools: &[Value],
    stream: bool,
    global_effort: Option<&'static str>,
) -> Value {
    let effort = reasoning_effort(spec, global_effort);
    build_payload_with_effort(spec, messages, tools, stream, effort)
}

pub fn build_payload_with_effort(
    spec: &ModelSpec,
    messages: &[Value],
    tools: &[Value],
    stream: bool,
    effort: Option<&str>,
) -> Value {
    let cache_marks = wants_cache_marks(spec);
    let messages = if cache_marks {
        with_cache_marks(messages)
    } else {
        messages.to_vec()
    };
    let mut payload = json!({
        "model": spec.model,
        "messages": messages,
        "temperature": TEMPERATURE,
        "stream": stream
    });
    if !tools.is_empty() {
        let marked_tools = if cache_marks {
            with_tool_cache_mark(tools)
        } else {
            tools.to_vec()
        };
        payload["tools"] = Value::Array(marked_tools);
        payload["tool_choice"] = json!(TOOL_CHOICE_AUTO);
    }
    if let Some(effort) = effort {
        payload["reasoning_effort"] = json!(effort);
    }
    payload
}
