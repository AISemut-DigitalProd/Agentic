use agentic_core::agent::AgentUi;
use agentic_core::ui_text::localize;

pub struct StderrUi;

impl AgentUi for StderrUi {
    fn log(&self, line: &str) {
        eprintln!("{}", localize(line));
    }

    fn status(&self, text: &str) {
        eprintln!("[{}]", localize(text));
    }
}
