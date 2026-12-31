use serde_json::Value;

use super::outcome::{DEFAULT_BLOCK_MESSAGE, HookOutcome};
use super::spec::HookEvent;

const BLOCK_VERB: &str = "block";
const MODIFY_VERB: &str = "modify";
const DIALECTS: [Dialect; 2] = [
    Dialect {
        verb: "action",
        primary: "message",
        secondary: "reason",
        payload: "args",
    },
    Dialect {
        verb: "decision",
        primary: "reason",
        secondary: "message",
        payload: "tool_input",
    },
];

struct Dialect {
    verb: &'static str,
    primary: &'static str,
    secondary: &'static str,
    payload: &'static str,
}

fn text_of(data: &Value, key: &str) -> Option<String> {
    data.get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

pub fn block_message(data: &Value, dialect_index: usize) -> String {
    let dialect = &DIALECTS[dialect_index];
    text_of(data, dialect.primary)
        .or_else(|| text_of(data, dialect.secondary))
        .unwrap_or_else(|| DEFAULT_BLOCK_MESSAGE.to_string())
}

fn parse_pre_tool(data: &Value) -> Option<HookOutcome> {
    let blocked = DIALECTS
        .iter()
        .position(|dialect| data.get(dialect.verb).and_then(Value::as_str) == Some(BLOCK_VERB));
    if let Some(index) = blocked {
        return Some(HookOutcome::Block(block_message(data, index)));
    }
    DIALECTS.iter().find_map(|dialect| {
        let wants_modify = data.get(dialect.verb).and_then(Value::as_str) == Some(MODIFY_VERB);
        let replacement = data
            .get(dialect.payload)
            .filter(|value| value.is_object())?;
        wants_modify.then(|| HookOutcome::Modify(replacement.clone()))
    })
}

fn parse_context(data: &Value) -> Option<HookOutcome> {
    text_of(data, "context")
        .filter(|text| !text.trim().is_empty())
        .map(HookOutcome::Context)
}

fn parse_stop(data: &Value) -> Option<HookOutcome> {
    parse_pre_tool(data).filter(|outcome| matches!(outcome, HookOutcome::Block(_)))
}

pub fn is_json_object(text: &str) -> bool {
    serde_json::from_str::<Value>(text).is_ok_and(|value| value.is_object())
}

pub fn parse_response(event: HookEvent, stdout: &str) -> Option<HookOutcome> {
    let data: Value = serde_json::from_str(stdout.trim()).ok()?;
    if !data.is_object() {
        return None;
    }
    match event {
        HookEvent::PreToolCall => parse_pre_tool(&data),
        HookEvent::PostToolCall | HookEvent::SessionStart => parse_context(&data),
        HookEvent::Stop => parse_stop(&data),
        HookEvent::RunEnd => None,
    }
}
