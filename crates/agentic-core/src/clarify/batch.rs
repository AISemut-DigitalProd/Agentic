use serde_json::Value;

use super::choices::{clean_choices, decorate_choices};

pub const MAX_QUESTIONS: usize = 5;
const QUESTION_REQUIRED_ERROR: &str = "question text is required";
const NO_QUESTIONS_ERROR: &str = "at least one question is required";
const QUESTIONS_NOT_LIST_ERROR: &str = "questions must be a list";
const TOO_MANY_QUESTIONS_ERROR: &str = "too many questions";
const QUESTION_ID_PREFIX: &str = "q";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClarifyQuestion {
    pub qid: String,
    pub id: Option<String>,
    pub question: String,
    pub choices: Vec<String>,
    pub choices_offered: Vec<String>,
    pub multi_select: bool,
}

pub fn normalize_batch(args: &Value) -> Result<Vec<ClarifyQuestion>, String> {
    let raw = match args.get("questions") {
        None | Some(Value::Null) => vec![args.clone()],
        Some(Value::Array(items)) => items.clone(),
        Some(_) => return Err(QUESTIONS_NOT_LIST_ERROR.to_string()),
    };
    if raw.is_empty() {
        return Err(NO_QUESTIONS_ERROR.to_string());
    }
    if raw.len() > MAX_QUESTIONS {
        return Err(format!("{TOO_MANY_QUESTIONS_ERROR} (max {MAX_QUESTIONS})"));
    }
    raw.iter()
        .enumerate()
        .map(|(index, item)| normalize_question(index, item))
        .collect()
}

fn normalize_question(index: usize, item: &Value) -> Result<ClarifyQuestion, String> {
    let fields = match item {
        Value::String(text) => serde_json::json!({ "question": text }),
        other => other.clone(),
    };
    let question = fields
        .get("question")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .ok_or_else(|| QUESTION_REQUIRED_ERROR.to_string())?;
    let offered = clean_choices(fields.get("choices").unwrap_or(&Value::Null))?;
    let multi_select = !offered.is_empty()
        && fields
            .get("multi_select")
            .and_then(Value::as_bool)
            .unwrap_or(false);
    Ok(ClarifyQuestion {
        qid: format!("{QUESTION_ID_PREFIX}{index}"),
        id: fields.get("id").and_then(Value::as_str).map(str::to_string),
        question: question.to_string(),
        choices: decorate_choices(&offered),
        choices_offered: offered,
        multi_select,
    })
}
