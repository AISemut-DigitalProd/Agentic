use std::future::Future;
use std::pin::Pin;

use serde_json::{Map, Value, json};

use super::batch::ClarifyQuestion;
use super::choices::strip_recommended;

pub const TIMEOUT_NOTICE: &str = "The user did not provide a response within the time limit. Use your best judgement to make the choice and proceed.";
const MULTI_SELECT_SEPARATOR: char = ',';

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClarifyReply {
    Text(String),
    Picks(Vec<String>),
    TimedOut,
}

pub type ClarifyFuture = Pin<Box<dyn Future<Output = ClarifyReply> + Send>>;

pub trait ClarifyPort: Send + Sync {
    fn ask(&self, question: &ClarifyQuestion) -> ClarifyFuture;
}

pub fn parse_multi_select(text: &str) -> Vec<String> {
    let trimmed = text.trim();
    if let Ok(Value::Array(items)) = serde_json::from_str::<Value>(trimmed) {
        return items
            .iter()
            .filter_map(Value::as_str)
            .filter_map(clean_pick)
            .collect();
    }
    trimmed
        .split(MULTI_SELECT_SEPARATOR)
        .filter_map(clean_pick)
        .collect()
}

fn clean_pick(pick: &str) -> Option<String> {
    let bare = strip_recommended(pick);
    (!bare.is_empty()).then_some(bare)
}

fn user_response(question: &ClarifyQuestion, reply: &ClarifyReply) -> Value {
    let picks = match reply {
        ClarifyReply::Picks(items) => items.iter().filter_map(|item| clean_pick(item)).collect(),
        ClarifyReply::Text(text) if question.multi_select => parse_multi_select(text),
        ClarifyReply::Text(text) => return json!(strip_recommended(text)),
        ClarifyReply::TimedOut => return json!(""),
    };
    if question.multi_select {
        return json!(picks);
    }
    json!(picks.first().cloned().unwrap_or_default())
}

pub async fn run_clarify(port: &dyn ClarifyPort, questions: &[ClarifyQuestion]) -> Value {
    let mut responses = Vec::new();
    let mut timed_out = false;
    for question in questions {
        let reply = if timed_out {
            ClarifyReply::TimedOut
        } else {
            port.ask(question).await
        };
        timed_out |= reply == ClarifyReply::TimedOut;
        responses.push(response_entry(question, &reply));
    }
    let mut result = Map::new();
    result.insert("responses".to_string(), Value::Array(responses));
    if timed_out {
        result.insert("timed_out".to_string(), json!(true));
        result.insert("notice".to_string(), json!(TIMEOUT_NOTICE));
    }
    Value::Object(result)
}

fn response_entry(question: &ClarifyQuestion, reply: &ClarifyReply) -> Value {
    let mut entry = Map::new();
    if let Some(id) = &question.id {
        entry.insert("id".to_string(), json!(id));
    }
    entry.insert("question".to_string(), json!(question.question));
    entry.insert(
        "choices_offered".to_string(),
        json!(question.choices_offered),
    );
    entry.insert("user_response".to_string(), user_response(question, reply));
    Value::Object(entry)
}
