use serde_json::{Map, Number, Value};

use super::spec::{ArgKind, ToolSpec};
use crate::llm::repair_json;

pub fn repair_arguments(spec: &ToolSpec, args: &Value) -> Value {
    let Some(object) = args.as_object() else {
        return args.clone();
    };
    let renamed = rename_aliases(spec, object);
    let repaired = renamed
        .into_iter()
        .map(|(field, value)| {
            let value = spec
                .kinds
                .get(&field)
                .map_or(value.clone(), |kind| coerce(*kind, &value));
            (field, value)
        })
        .collect();
    Value::Object(repaired)
}

fn rename_aliases(spec: &ToolSpec, object: &Map<String, Value>) -> Map<String, Value> {
    let mut renamed = Map::new();
    for (key, value) in object {
        let field = canonical_field(spec, key, object).unwrap_or_else(|| key.clone());
        renamed.insert(field, value.clone());
    }
    renamed
}

fn canonical_field(spec: &ToolSpec, key: &str, object: &Map<String, Value>) -> Option<String> {
    let trimmed = key.trim();
    if is_known(spec, trimmed) {
        return (trimmed != key && !object.contains_key(trimmed)).then(|| trimmed.to_string());
    }
    let folded = fold(trimmed);
    let mut matches = known_fields(spec).filter(|field| fold(field) == folded);
    let field = matches.next()?;
    if matches.next().is_some() || object.contains_key(field) {
        return None;
    }
    Some(field.to_string())
}

fn known_fields(spec: &ToolSpec) -> impl Iterator<Item = &str> {
    spec.kinds
        .keys()
        .chain(spec.required.iter())
        .map(String::as_str)
}

fn is_known(spec: &ToolSpec, key: &str) -> bool {
    known_fields(spec).any(|field| field == key)
}

fn fold(name: &str) -> String {
    name.chars()
        .filter(|character| *character != '_' && *character != '-')
        .flat_map(char::to_lowercase)
        .collect()
}

fn coerce(kind: ArgKind, value: &Value) -> Value {
    if kind.accepts(value) {
        return value.clone();
    }
    let coerced = match value {
        Value::String(text) => from_text(kind, text),
        Value::Number(number) => from_number(kind, number, value),
        Value::Bool(flag) if kind == ArgKind::String => Some(Value::String(flag.to_string())),
        _ => None,
    };
    coerced.unwrap_or_else(|| value.clone())
}

fn from_number(kind: ArgKind, number: &Number, value: &Value) -> Option<Value> {
    match kind {
        ArgKind::String => Some(Value::String(number.to_string())),
        ArgKind::Integer => whole_number(number.as_f64()?),
        _ => kind.accepts(value).then(|| value.clone()),
    }
}

fn whole_number(float: f64) -> Option<Value> {
    (float.fract() == 0.0 && float.abs() < i64::MAX as f64).then(|| Value::from(float as i64))
}

fn from_text(kind: ArgKind, text: &str) -> Option<Value> {
    let trimmed = text.trim();
    match kind {
        ArgKind::String => None,
        ArgKind::Integer => parse_integer(trimmed),
        ArgKind::Number => parse_number(trimmed),
        ArgKind::Boolean => parse_bool(trimmed),
        ArgKind::Array | ArgKind::Object => parse_structure(kind, trimmed),
    }
}

fn parse_integer(text: &str) -> Option<Value> {
    if let Ok(integer) = text.parse::<i64>() {
        return Some(Value::from(integer));
    }
    whole_number(text.parse::<f64>().ok()?)
}

fn parse_number(text: &str) -> Option<Value> {
    if let Ok(integer) = text.parse::<i64>() {
        return Some(Value::from(integer));
    }
    Number::from_f64(text.parse::<f64>().ok()?).map(Value::Number)
}

fn parse_bool(text: &str) -> Option<Value> {
    match text.to_ascii_lowercase().as_str() {
        "true" => Some(Value::Bool(true)),
        "false" => Some(Value::Bool(false)),
        _ => None,
    }
}

fn parse_structure(kind: ArgKind, text: &str) -> Option<Value> {
    let parsed = serde_json::from_str::<Value>(text)
        .ok()
        .or_else(|| repair_json(text))?;
    kind.accepts(&parsed).then_some(parsed)
}
