use super::observation::push_observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::guard::classify_failure;
use crate::ui_text::{
    self, HOPELESS_NOTICE_LOG, HOPELESS_STOP_LOG, SOURCE_SKIPPED_LOG, SOURCES_BLOCKED_REASON,
    SOURCES_BLOCKED_STOP_STATUS, localize,
};

pub const MAX_BLOCKED_SOURCES: u32 = 4;
pub(super) const RESEARCH_TOOLS: [&str; 2] = ["web_search", "web_extract"];
const SOURCE_UNAVAILABLE_HINT: &str = "SOURCE UNAVAILABLE: this site refused automated access. Do not retry it and do not ask the user to sign in; use a different source.";
const STOPPED_OBSERVATION_PREFIX: &str = "The run stopped: ";

pub(super) fn is_refused_research(action_key: &str, detail: &str) -> bool {
    RESEARCH_TOOLS.contains(&action_key) && !classify_failure(detail).is_retryable()
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn skip_refused_source(&mut self, action_key: &str, detail: &str) -> bool {
        self.state.blocked_sources += 1;
        let count = self.state.blocked_sources.to_string();
        if self.state.blocked_sources >= MAX_BLOCKED_SOURCES {
            let reason = ui_text::render(SOURCES_BLOCKED_REASON, &[("count", &count)]);
            self.stop_hopeless(SOURCES_BLOCKED_STOP_STATUS, &reason);
            return false;
        }
        self.ui.log(&ui_text::render(
            SOURCE_SKIPPED_LOG,
            &[
                ("tool", action_key),
                ("count", &count),
                ("limit", &MAX_BLOCKED_SOURCES.to_string()),
            ],
        ));
        push_observation(
            &mut self.state,
            format!("{SOURCE_UNAVAILABLE_HINT} ({action_key}: {detail})"),
        );
        true
    }

    pub(super) fn stop_hopeless(&mut self, status: &str, reason: &str) {
        self.settle_skills(false);
        push_observation(
            &mut self.state,
            format!("{STOPPED_OBSERVATION_PREFIX}{reason}"),
        );
        self.ui.log(&ui_text::render(
            HOPELESS_STOP_LOG,
            &[("status", localize(status))],
        ));
        self.ui
            .log(&ui_text::render(HOPELESS_NOTICE_LOG, &[("reason", reason)]));
        self.finish_run(status);
    }
}
