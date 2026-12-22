use serde_json::Value;

pub const MAX_CHOICES: usize = 4;
pub const RECOMMENDED_LABEL: &str = "(Recommended)";
const CHOICE_FIELDS: [&str; 4] = ["label", "description", "text", "title"];
const CHOICES_NOT_LIST_ERROR: &str = "choices must be a list";

pub fn clean_choices(raw: &Value) -> Result<Vec<String>, String> {
    match raw {
        Value::Null => Ok(Vec::new()),
        Value::Array(items) => Ok(items
            .iter()
            .filter_map(flatten_choice)
            .take(MAX_CHOICES)
            .collect()),
        _ => Err(CHOICES_NOT_LIST_ERROR.to_string()),
    }
}

fn flatten_choice(item: &Value) -> Option<String> {
    let text = match item {
        Value::String(text) => text.clone(),
        Value::Object(fields) => CHOICE_FIELDS
            .iter()
            .filter_map(|name| fields.get(*name).and_then(Value::as_str))
            .map(str::trim)
            .find(|text| !text.is_empty())?
            .to_string(),
        _ => return None,
    };
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

pub fn decorate_choices(choices: &[String]) -> Vec<String> {
    let mut decorated = choices.to_vec();
    if decorated.len() < 2 {
        return decorated;
    }
    let first = &mut decorated[0];
    if !first.ends_with(RECOMMENDED_LABEL) {
        first.push(' ');
        first.push_str(RECOMMENDED_LABEL);
    }
    decorated
}

pub fn strip_recommended(answer: &str) -> String {
    let trimmed = answer.trim();
    match trimmed.strip_suffix(RECOMMENDED_LABEL) {
        Some(bare) => bare.trim_end().to_string(),
        None => trimmed.to_string(),
    }
}
