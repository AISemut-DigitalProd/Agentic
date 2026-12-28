use std::sync::{Mutex, MutexGuard, PoisonError};

use agentic_core::agent::{SideAnswer, parse_side_question};
use agentic_core::ui_text::{SIDE_ANSWER_LOG, SIDE_FAILED_LOG, SIDE_NO_AGENT_LOG, render};
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::panel_ui::emit_log;
use crate::state::AppState;

struct PendingSideAnswer {
    question: String,
    answer: SideAnswer,
}

#[derive(Default)]
pub struct SideQuestions {
    pending: Mutex<Vec<PendingSideAnswer>>,
}

impl SideQuestions {
    fn pending(&self) -> MutexGuard<'_, Vec<PendingSideAnswer>> {
        self.pending.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn add(&self, question: &str, answer: SideAnswer) {
        self.pending().push(PendingSideAnswer {
            question: question.to_string(),
            answer,
        });
    }

    fn take_finished(&self) -> Vec<(String, Result<String, String>)> {
        let mut pending = self.pending();
        let mut finished = Vec::new();
        pending.retain(|entry| match entry.answer.poll() {
            Some(result) => {
                finished.push((entry.question.clone(), result));
                false
            }
            None => true,
        });
        finished
    }
}

pub fn handle_chat(app: &AppHandle, text: &str) -> bool {
    let Some(question) = parse_side_question(text) else {
        return false;
    };
    if let Err(message) = app.state::<AppState>().parental.check_prompt(question) {
        emit_log(app, &message);
        return true;
    }
    let host = app.state::<AgentHost>();
    let asked = host
        .runtime()
        .as_ref()
        .map(|runtime| runtime.ask_side_question(question));
    match asked {
        Some(Ok(answer)) => host.side_questions().add(question, answer),
        Some(Err(error)) => emit_failure(app, &error),
        None => emit_log(app, SIDE_NO_AGENT_LOG),
    }
    true
}

pub fn deliver_finished(app: &AppHandle) {
    let finished = app.state::<AgentHost>().side_questions().take_finished();
    for (question, result) in finished {
        match result {
            Ok(answer) => emit_log(
                app,
                &render(
                    SIDE_ANSWER_LOG,
                    &[("question", &question), ("answer", &answer)],
                ),
            ),
            Err(error) => emit_failure(app, &error),
        }
    }
}

fn emit_failure(app: &AppHandle, error: &str) {
    emit_log(app, &render(SIDE_FAILED_LOG, &[("error", error)]));
}
