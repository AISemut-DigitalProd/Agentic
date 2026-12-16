#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompletionEvent {
    Observation { text: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionOutcome {
    Continue { observation: String },
    Async,
    Done { summary: String },
    AskUser { question: String },
    Stop { reason: String },
}
