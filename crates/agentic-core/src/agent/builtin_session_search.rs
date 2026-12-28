use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::session_search_format::{format_hits, format_summaries, format_view};
use crate::checkpoint::{DEFAULT_SCROLL_WINDOW, RunStore};
use crate::safety::fence_untrusted_content;
use crate::ui_text;

const DEFAULT_SESSION_LIMIT: u64 = 5;
const SESSION_LABEL: &str = "past_sessions";
const MIN_SESSION_LIMIT: u64 = 1;
const MAX_SESSION_LIMIT: u64 = 20;

enum SessionRequest {
    Search {
        query: String,
        limit: usize,
    },
    Scroll {
        id: String,
        around: usize,
        window: usize,
    },
    Read {
        id: String,
    },
    Browse {
        limit: usize,
    },
}

impl SessionRequest {
    fn parse(action: &Value) -> Self {
        let limit = action["limit"]
            .as_u64()
            .unwrap_or(DEFAULT_SESSION_LIMIT)
            .clamp(MIN_SESSION_LIMIT, MAX_SESSION_LIMIT) as usize;
        let query = action["query"].as_str().unwrap_or_default().trim();
        let id = action["session_id"].as_str().unwrap_or_default().trim();
        if !query.is_empty() {
            return Self::Search {
                query: query.to_string(),
                limit,
            };
        }
        if id.is_empty() {
            return Self::Browse { limit };
        }
        let id = id.to_string();
        match action["around_message"].as_u64() {
            Some(around) => Self::Scroll {
                id,
                around: around as usize,
                window: action["window"]
                    .as_u64()
                    .map_or(DEFAULT_SCROLL_WINDOW, |window| window as usize),
            },
            None => Self::Read { id },
        }
    }
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn session_search(&mut self, action: &Value) -> ActionOutcome {
        let request = SessionRequest::parse(action);
        let (log, observation) = answer(self.runs.as_ref(), &request);
        self.ui.log(&log);
        ActionOutcome::Continue {
            observation: fence_untrusted_content(SESSION_LABEL, &observation),
        }
    }
}

fn answer(runs: Option<&RunStore>, request: &SessionRequest) -> (String, String) {
    match request {
        SessionRequest::Search { query, limit } => {
            let hits = runs.map_or(Ok(Vec::new()), |runs| runs.search(query, *limit));
            let count = hits.as_ref().map_or(0, Vec::len).to_string();
            (
                ui_text::render(
                    ui_text::SESSION_SEARCH_HITS_LOG,
                    &[("query", query), ("count", &count)],
                ),
                format_hits(query, hits),
            )
        }
        SessionRequest::Browse { limit } => (
            ui_text::SESSION_SEARCH_BROWSE_LOG.to_string(),
            format_summaries(runs.map_or(Ok(Vec::new()), |runs| runs.browse_sessions(*limit))),
        ),
        SessionRequest::Read { id } => (
            ui_text::render(ui_text::SESSION_SEARCH_READ_LOG, &[("id", id)]),
            format_view(id, runs.and_then(|runs| runs.read_session(id))),
        ),
        SessionRequest::Scroll { id, around, window } => (
            ui_text::render(
                ui_text::SESSION_SEARCH_SCROLL_LOG,
                &[("id", id), ("around", &around.to_string())],
            ),
            format_view(
                id,
                runs.and_then(|runs| runs.scroll_session(id, *around, *window)),
            ),
        ),
    }
}
