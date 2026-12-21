use std::time::Instant;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::render_outputs::OutputDraft;
use super::runtime::AgentRuntime;
use crate::fibo::{FiboOutcome, FiboRequest, FiboResult, FiboRunner, wrap_fibo_output_html};
use crate::output::normalize_output_slug;
use crate::ui_text;

pub const FIBO_UNAVAILABLE: &str = "FIBO is not configured.";
const FIBO_TOOL: &str = "fibo";
const DEFAULT_TITLE: &str = "FIBO image";
const DEFAULT_TIMEOUT_SECS: u64 = 90;
const NO_IMAGE: &str = "none";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_fibo(mut self, runner: FiboRunner) -> Self {
        self.fibo = Some(runner);
        self
    }

    pub(super) fn fibo(&mut self, action: &Value) -> ActionOutcome {
        let Some(runner) = self.fibo.as_ref() else {
            return ActionOutcome::Continue {
                observation: FIBO_UNAVAILABLE.into(),
            };
        };
        let request = FiboRequest::from_action(action);
        let name = action["name"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string();
        let slug = normalize_output_slug(if name.is_empty() {
            &request.prompt
        } else {
            &name
        });
        let title = if name.is_empty() {
            DEFAULT_TITLE.to_string()
        } else {
            name
        };
        let timeout = action["timeout_secs"]
            .as_u64()
            .unwrap_or(DEFAULT_TIMEOUT_SECS);
        self.ui
            .log(&ui_text::render(ui_text::FIBO_LOG, &[("slug", &slug)]));
        runner.spawn(title, slug, request, timeout);
        ActionOutcome::Async
    }

    pub(super) fn accept_fibo(&mut self, outcome: FiboOutcome, now: Instant) {
        if !self.state.running && !self.state.awaiting_completion {
            return;
        }
        self.state.awaiting_completion = false;
        let observation = match outcome.result {
            Ok(result) => self.publish_fibo(&outcome.title, &outcome.slug, &result),
            Err(error) => {
                self.note_tool_failure(FIBO_TOOL, &error);
                format!(
                    "fibo error: {error} Fix the request or return the schema-only structured prompt via use_skill(\"fibo-structured-image\")."
                )
            }
        };
        self.apply_outcome(ActionOutcome::Continue { observation }, now);
    }

    fn publish_fibo(&mut self, title: &str, slug: &str, result: &FiboResult) -> String {
        let html = wrap_fibo_output_html(title, result);
        let written = self
            .artifact_file(slug)
            .and_then(|file| self.write_artifact(&file, &html).map(|()| file));
        let file = match written {
            Ok(file) => file,
            Err(error) => {
                self.note_tool_failure(FIBO_TOOL, &error);
                return format!("fibo card write failed: {error}");
            }
        };
        let draft = OutputDraft {
            slug,
            title,
            kind: "image",
            summary: &result.note,
            path: &file,
        };
        let revision = self.publish_output(draft);
        self.state.verified = true;
        self.note_tool_success(FIBO_TOOL);
        format!(
            "fibo OK ({}): structured FIBO prompt saved; card '{title}' v{revision} updated in Output Pane. image_url={}. note={}",
            result.provider,
            result.image_url.as_deref().unwrap_or(NO_IMAGE),
            result.note
        )
    }
}
