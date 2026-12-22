use serde_json::Value;

pub const MAX_SCHEMA_ERRORS: usize = 10;
const ROOT_PATH: &str = "$";

pub fn validate_schema(value: &Value, schema: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    check(value, schema, ROOT_PATH, &mut errors);
    errors.truncate(MAX_SCHEMA_ERRORS);
    errors
}

fn check(value: &Value, schema: &Value, path: &str, errors: &mut Vec<String>) {
    if errors.len() >= MAX_SCHEMA_ERRORS {
        return;
    }
    check_type(value, schema, path, errors);
    check_enum(value, schema, path, errors);
    match value {
        Value::Object(_) => check_object(value, schema, path, errors),
        Value::Array(_) => check_array(value, schema, path, errors),
        _ => {}
    }
}

fn type_matches(value: &Value, name: &str) -> bool {
    match name {
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "boolean" => value.is_boolean(),
        "null" => value.is_null(),
        "number" => value.is_number(),
        "integer" => {
            value.is_i64() || value.is_u64() || value.as_f64().is_some_and(|n| n.fract() == 0.0)
        }
        _ => true,
    }
}

fn declared_types(schema: &Value) -> Vec<&str> {
    match &schema["type"] {
        Value::String(name) => vec![name.as_str()],
        Value::Array(names) => names.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    }
}

fn check_type(value: &Value, schema: &Value, path: &str, errors: &mut Vec<String>) {
    let types = declared_types(schema);
    if types.is_empty() || types.iter().any(|name| type_matches(value, name)) {
        return;
    }
    errors.push(format!("{path}: expected type {}", types.join(" or ")));
}

fn check_enum(value: &Value, schema: &Value, path: &str, errors: &mut Vec<String>) {
    let Some(allowed) = schema["enum"].as_array() else {
        return;
    };
    if allowed.contains(value) {
        return;
    }
    errors.push(format!("{path}: value is not one of the allowed values"));
}

fn check_object(value: &Value, schema: &Value, path: &str, errors: &mut Vec<String>) {
    let object = value.as_object().into_iter().flatten();
    let properties = schema["properties"].as_object();
    for name in schema["required"].as_array().into_iter().flatten() {
        let Some(name) = name.as_str() else { continue };
        if value.get(name).is_none() {
            errors.push(format!("{path}: missing required property '{name}'"));
        }
    }
    for (key, child) in object {
        let child_path = format!("{path}.{key}");
        match properties.and_then(|known| known.get(key)) {
            Some(child_schema) => check(child, child_schema, &child_path, errors),
            None if schema["additionalProperties"] == Value::Bool(false) => {
                errors.push(format!("{child_path}: additional property is not allowed"));
            }
            None => {}
        }
    }
}

fn check_array(value: &Value, schema: &Value, path: &str, errors: &mut Vec<String>) {
    let items = value.as_array().map(Vec::as_slice).unwrap_or_default();
    if let Some(min) = schema["minItems"]
        .as_u64()
        .filter(|min| (items.len() as u64) < *min)
    {
        errors.push(format!("{path}: expected at least {min} items"));
    }
    if let Some(max) = schema["maxItems"]
        .as_u64()
        .filter(|max| (items.len() as u64) > *max)
    {
        errors.push(format!("{path}: expected at most {max} items"));
    }
    if !schema["items"].is_object() {
        return;
    }
    for (index, item) in items.iter().enumerate() {
        check(item, &schema["items"], &format!("{path}[{index}]"), errors);
    }
}
