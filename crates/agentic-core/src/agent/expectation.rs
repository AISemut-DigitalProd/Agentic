use serde_json::Value;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::ui_text::{self, DISPATCH_WHY_LOG};

const EXPECT_CHARS: usize = 240;
const WHY_CHARS: usize = 140;
const EXPECT_KEEPERS: [&str; 2] = ["note", "milestone_update"];

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn remember_expectation(&mut self, name: &str, action: &Value) {
        let expect = action["expect"].as_str().map(str::trim).unwrap_or_default();
        if !expect.is_empty() {
            self.state.last_expect = Some(expect.chars().take(EXPECT_CHARS).collect());
        } else if !EXPECT_KEEPERS.contains(&name) {
            self.state.last_expect = None;
        }
        let why = action["why"].as_str().map(str::trim).unwrap_or_default();
        if !why.is_empty() {
            let short_why: String = why.chars().take(WHY_CHARS).collect();
            self.ui
                .log(&ui_text::render(DISPATCH_WHY_LOG, &[("why", &short_why)]));
        }
    }
}
