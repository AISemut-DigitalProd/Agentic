use serde_json::Value;

use super::state::AgentState;
use crate::tools::is_read_only;

pub const MAX_RUN_STEPS: usize = 12;
const STEP_CHARS: usize = 120;
const REASON_KEY: &str = "why";
const TARGET_KEYS: [&str; 6] = ["url", "query", "selector", "path", "key", "name"];
const RUN_CONTROL_TOOLS: [&str; 3] = ["done", "ask_user", "need_continuation"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunStep {
    pub tool: String,
    pub line: String,
}

pub fn record_run_step(state: &mut AgentState, name: &str, action: &Value) {
    if RUN_CONTROL_TOOLS.contains(&name) {
        return;
    }
    let line = step_line(name, action);
    let repeated = state
        .run_steps
        .last()
        .is_some_and(|previous| previous.line == line);
    if repeated || state.run_steps.len() >= MAX_RUN_STEPS {
        return;
    }
    state.run_steps.push(RunStep {
        tool: name.to_string(),
        line,
    });
}

pub fn is_procedural_run(steps: &[RunStep]) -> bool {
    steps.iter().any(|step| !is_read_only(&step.tool))
}

fn step_line(name: &str, action: &Value) -> String {
    let line = match text_field(action, REASON_KEY) {
        Some(reason) => format!("{reason} ({name})"),
        None => match TARGET_KEYS.iter().find_map(|key| text_field(action, key)) {
            Some(target) => format!("{name}: {target}"),
            None => name.to_string(),
        },
    };
    line.chars().take(STEP_CHARS).collect()
}

fn text_field<'a>(action: &'a Value, key: &str) -> Option<&'a str> {
    action[key]
        .as_str()
        .map(str::trim)
        .filter(|text| !text.is_empty())
}
