use serde_json::{Value, json};

use super::schema::validate_schema;
use super::worker::WorkerPort;
use crate::llm::ModelSpec;

pub const MAX_SCHEMA_RETRIES: usize = 1;
pub const EMPTY_RESPONSE_ERROR: &str =
    "Response was empty — expected a JSON object matching the schema.";
const CONTRACT_HEADER: &str = "OUTPUT CONTRACT (machine-validated):\nYour FINAL response must be ONLY the JSON value that validates against this JSON Schema — no prose before or after it, no code fence, no explanation.";
const FENCE: &str = "```";
const RETRY_INTRO: &str = "Your previous response did not satisfy the output contract:";
const RETRY_OUTRO: &str = "Reply with ONLY the corrected JSON value — no prose, no code fence.";

pub fn coerce_schema(raw: &Value) -> Option<Value> {
    match raw {
        Value::Object(_) => Some(raw.clone()),
        Value::String(text) => serde_json::from_str::<Value>(text)
            .ok()
            .filter(Value::is_object),
        _ => None,
    }
}

pub fn append_output_contract(messages: &mut [Value], schema: &Value) {
    let Some(last_user) = messages
        .iter_mut()
        .rev()
        .find(|message| message["role"] == "user")
    else {
        return;
    };
    let current = last_user["content"].as_str().unwrap_or_default();
    let schema_text = serde_json::to_string_pretty(schema).unwrap_or_default();
    last_user["content"] = json!(format!("{current}\n\n{CONTRACT_HEADER}\n{schema_text}"));
}

pub fn parse_output(text: &str) -> Result<Value, String> {
    let body = text.trim();
    if body.is_empty() {
        return Err(EMPTY_RESPONSE_ERROR.to_string());
    }
    let unfenced = strip_fence(body);
    match serde_json::from_str::<Value>(&unfenced) {
        Ok(value) => Ok(value),
        Err(error) => {
            outer_span(&unfenced).ok_or_else(|| format!("Response is not valid JSON: {error}"))
        }
    }
}

fn strip_fence(body: &str) -> String {
    let Some(rest) = body.strip_prefix(FENCE) else {
        return body.to_string();
    };
    let rest = rest.split_once('\n').map_or("", |(_, tail)| tail);
    rest.trim_end().trim_end_matches(FENCE).trim().to_string()
}

fn outer_span(text: &str) -> Option<Value> {
    let mut openers: Vec<(usize, char)> = ['{', '[']
        .iter()
        .filter_map(|open| text.find(*open).map(|at| (at, *open)))
        .collect();
    openers.sort();
    openers.into_iter().find_map(|(start, open)| {
        let close = if open == '{' { '}' } else { ']' };
        let end = text.rfind(close).filter(|end| *end > start)?;
        serde_json::from_str(&text[start..=end]).ok()
    })
}

pub fn validate_output(text: &str, schema: &Value) -> Result<Value, Vec<String>> {
    let value = parse_output(text).map_err(|error| vec![error])?;
    match validate_schema(&value, schema).as_slice() {
        [] => Ok(value),
        errors => Err(errors.to_vec()),
    }
}

pub fn retry_message(errors: &[String]) -> String {
    let lines: Vec<String> = errors.iter().map(|error| format!("- {error}")).collect();
    format!("{RETRY_INTRO}\n{}\n\n{RETRY_OUTRO}", lines.join("\n"))
}

pub async fn run_contracted(
    port: &dyn WorkerPort,
    models: Vec<ModelSpec>,
    mut messages: Vec<Value>,
    schema: &Value,
) -> Result<Value, Vec<String>> {
    append_output_contract(&mut messages, schema);
    let mut errors = Vec::new();
    for attempt in 0..=MAX_SCHEMA_RETRIES {
        let (text, _) = port
            .run(models.clone(), messages.clone())
            .await
            .map_err(|error| vec![error])?;
        match validate_output(&text, schema) {
            Ok(value) => return Ok(value),
            Err(found) => errors = found,
        }
        if attempt < MAX_SCHEMA_RETRIES {
            messages.push(json!({"role": "assistant", "content": text}));
            messages.push(json!({"role": "user", "content": retry_message(&errors)}));
        }
    }
    Err(errors)
}
