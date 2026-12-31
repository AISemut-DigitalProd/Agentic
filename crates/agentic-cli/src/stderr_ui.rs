use agentic_core::agent::AgentUi;
use agentic_core::ui_text::{DISPATCH_DONE_LOG, localize};

const TEMPLATE_FIELD_START: char = '{';

pub struct StderrUi;

impl AgentUi for StderrUi {
    fn log(&self, line: &str) {
        let line = localize(line);
        if is_final_answer_line(line) {
            return;
        }
        eprintln!("{line}");
    }

    fn status(&self, text: &str) {
        eprintln!("[{}]", localize(text));
    }
}

fn is_final_answer_line(line: &str) -> bool {
    let marker = DISPATCH_DONE_LOG
        .split(TEMPLATE_FIELD_START)
        .next()
        .unwrap_or_default();
    !marker.is_empty() && line.starts_with(marker)
}
