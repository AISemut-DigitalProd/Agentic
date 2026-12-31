use serde_json::{Map, Value};

use super::coerce::repair_arguments;
use super::spec::ToolSpec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejection {
    pub tool: String,
    pub message: String,
}

pub fn validate(spec: &ToolSpec, args: &Value) -> Result<(), Rejection> {
    let repaired = repair_arguments(spec, args);
    let Some(detail) = first_problem(spec, &repaired) else {
        return Ok(());
    };
    let message = spec
        .rejection_message
        .clone()
        .unwrap_or_else(|| format!("Invalid arguments for {}: {detail}.", spec.name));
    Err(Rejection {
        tool: spec.name.clone(),
        message,
    })
}

fn first_problem(spec: &ToolSpec, args: &Value) -> Option<String> {
    let empty = Map::new();
    let object = args.as_object().unwrap_or(&empty);
    missing_field(spec, object)
        .or_else(|| wrong_kind(spec, object))
        .or_else(|| oversized(spec, object))
}

fn missing_field(spec: &ToolSpec, object: &Map<String, Value>) -> Option<String> {
    spec.required
        .iter()
        .find(|field| is_missing(spec, object.get(*field)))
        .map(|field| format!("missing required field '{field}'"))
}

fn wrong_kind(spec: &ToolSpec, object: &Map<String, Value>) -> Option<String> {
    spec.kinds.iter().find_map(|(field, kind)| {
        let value = object.get(field).filter(|value| !value.is_null())?;
        (!kind.accepts(value)).then(|| {
            format!(
                "field '{field}' must be {} but got {}",
                kind.label(),
                value_kind(value)
            )
        })
    })
}

fn oversized(spec: &ToolSpec, object: &Map<String, Value>) -> Option<String> {
    spec.byte_limits.iter().find_map(|(field, limit)| {
        let size = object.get(field)?.to_string().len();
        (size > *limit).then(|| format!("field '{field}' exceeds {limit} bytes"))
    })
}

fn is_missing(spec: &ToolSpec, value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => true,
        Some(Value::String(text)) => spec.reject_blank && text.trim().is_empty(),
        Some(_) => false,
    }
}

fn value_kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}
