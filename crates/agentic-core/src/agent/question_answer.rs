use super::question::Question;
use crate::clarify::{ClarifyQuestion, ClarifyReply, clarify_result};

const ANSWER_PREFIX: &str = "User answer: ";
const QUESTION_ID: &str = "q0";

impl Question {
    pub fn answer_message(&self, text: &str) -> String {
        if self.choices.is_empty() {
            return format!("{ANSWER_PREFIX}{text}");
        }
        let question = ClarifyQuestion {
            qid: QUESTION_ID.to_string(),
            id: None,
            question: self.text.clone(),
            choices: self.choices.clone(),
            choices_offered: self.choices.clone(),
            multi_select: false,
        };
        let reply = ClarifyReply::Text(text.to_string());
        let result = clarify_result(&[question], &[reply]);
        format!("{ANSWER_PREFIX}{result}")
    }
}
