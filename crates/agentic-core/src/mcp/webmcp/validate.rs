use serde_json::{Map, Value};

use super::json_kind::{json_kind, type_matches};

const ROOT_PATH: &str = "args";

pub fn validate_webmcp_args(args: &Value, schema: &Value) -> Result<(), String> {
    validate_against(args, schema, ROOT_PATH)
}

fn validate_against(value: &Value, schema: &Value, path: &str) -> Result<(), String> {
    let Some(spec) = schema.as_object().filter(|spec| !spec.is_empty()) else {
        return Ok(());
    };
    check_type(value, spec, path)?;
    check_enum(value, spec, path)?;
    check_required(value, spec, path)?;
    check_children(value, spec, path)?;
    check_number(value, spec, path)?;
    check_length(value, spec, path)
}

fn check_type(value: &Value, spec: &Map<String, Value>, path: &str) -> Result<(), String> {
    let kinds: Vec<&str> = match spec.get("type") {
        Some(Value::String(kind)) => vec![kind.as_str()],
        Some(Value::Array(kinds)) => kinds.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    if kinds.is_empty() || kinds.iter().any(|kind| type_matches(value, kind)) {
        return Ok(());
    }
    Err(format!(
        "{path}: expected {}, got {}",
        kinds.join(" or "),
        json_kind(value)
    ))
}

fn check_enum(value: &Value, spec: &Map<String, Value>, path: &str) -> Result<(), String> {
    let Some(options) = spec.get("enum").and_then(Value::as_array) else {
        return Ok(());
    };
    if options.iter().any(|option| option == value) {
        return Ok(());
    }
    let allowed: Vec<String> = options.iter().map(Value::to_string).collect();
    Err(format!("{path}: must be one of [{}]", allowed.join(", ")))
}

fn check_required(value: &Value, spec: &Map<String, Value>, path: &str) -> Result<(), String> {
    let Some(required) = spec.get("required").and_then(Value::as_array) else {
        return Ok(());
    };
    let map = value
        .as_object()
        .ok_or_else(|| format!("{path}: must be an object with required properties"))?;
    match required
        .iter()
        .filter_map(Value::as_str)
        .find(|key| !map.contains_key(*key))
    {
        Some(missing) => Err(format!("{path}.{missing}: missing required property")),
        None => Ok(()),
    }
}

fn check_children(value: &Value, spec: &Map<String, Value>, path: &str) -> Result<(), String> {
    if let (Some(properties), Some(map)) = (
        spec.get("properties").and_then(Value::as_object),
        value.as_object(),
    ) {
        for (key, child) in properties {
            if let Some(field) = map.get(key) {
                validate_against(field, child, &format!("{path}.{key}"))?;
            }
        }
    }
    if let (Some(items), Some(array)) = (spec.get("items"), value.as_array()) {
        for (index, item) in array.iter().enumerate() {
            validate_against(item, items, &format!("{path}[{index}]"))?;
        }
    }
    Ok(())
}

fn check_number(value: &Value, spec: &Map<String, Value>, path: &str) -> Result<(), String> {
    let Some(number) = value.as_f64() else {
        return Ok(());
    };
    if let Some(min) = spec.get("minimum").and_then(Value::as_f64)
        && number < min
    {
        return Err(format!("{path}: must be >= {min}"));
    }
    if let Some(max) = spec.get("maximum").and_then(Value::as_f64)
        && number > max
    {
        return Err(format!("{path}: must be <= {max}"));
    }
    Ok(())
}

fn check_length(value: &Value, spec: &Map<String, Value>, path: &str) -> Result<(), String> {
    let Some(text) = value.as_str() else {
        return Ok(());
    };
    let length = text.chars().count() as u64;
    if let Some(min) = spec.get("minLength").and_then(Value::as_u64)
        && length < min
    {
        return Err(format!("{path}: must be at least {min} characters"));
    }
    if let Some(max) = spec.get("maxLength").and_then(Value::as_u64)
        && length > max
    {
        return Err(format!("{path}: must be at most {max} characters"));
    }
    Ok(())
}
