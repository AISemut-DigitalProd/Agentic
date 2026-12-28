use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::clarify::clean_choices;

pub const MAX_CHOICES: usize = 5;
pub const MAX_CHOICE_CHARS: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub text: String,
    pub choices: Vec<String>,
}

impl Question {
    pub fn from_action(value: &Value) -> Option<Self> {
        let text = value.get("question")?.as_str()?.trim();
        if text.is_empty() {
            return None;
        }
        let choices = match value.get("choices") {
            None | Some(Value::Null) => &[][..],
            Some(value) => value.as_array()?,
        };
        if choices.len() > MAX_CHOICES {
            return None;
        }
        let mut normalized: Vec<String> = Vec::with_capacity(choices.len());
        for choice in choices {
            let flattened = flatten_choice(choice)?;
            let choice = flattened.trim();
            if choice.is_empty() || choice.chars().count() > MAX_CHOICE_CHARS {
                return None;
            }
            if !normalized.iter().any(|item| item == choice) {
                normalized.push(choice.to_owned());
            }
        }
        Some(Self {
            text: text.to_owned(),
            choices: normalized,
        })
    }
}

fn flatten_choice(choice: &Value) -> Option<String> {
    if let Some(text) = choice.as_str() {
        return Some(text.to_string());
    }
    if !choice.is_object() {
        return None;
    }
    clean_choices(&json!([choice])).ok()?.into_iter().next()
}
