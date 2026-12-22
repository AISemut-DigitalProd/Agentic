use serde_json::Value;

use super::spec::ArgKind;

pub fn required_fields(schema: &Value) -> Vec<String> {
    schema["required"]
        .as_array()
        .map(|fields| {
            fields
                .iter()
                .filter_map(|field| field.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

pub fn kind_map(schema: &Value) -> Vec<(String, ArgKind)> {
    schema["properties"]
        .as_object()
        .map(|properties| {
            properties
                .iter()
                .filter_map(|(field, definition)| {
                    let kind = ArgKind::from_schema(definition["type"].as_str()?)?;
                    Some((field.clone(), kind))
                })
                .collect()
        })
        .unwrap_or_default()
}
