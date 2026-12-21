use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::external::{
    ExternalRunner, PaperBananaJob, PaperBananaRequest, opencli_args, parse_and_validate_args,
};
use crate::output::normalize_output_slug;
use crate::ui_text;

pub const EXTERNAL_UNAVAILABLE: &str = "External integrations are not configured.";
pub const OPENCLI_NEEDS_ARGS: &str = "opencli needs arguments, e.g. [\"list\"], [\"doctor\"], or [\"hn\", \"top\", \"--limit\", \"10\"].";
const OPENCLI_TIMEOUT_SECS: u64 = 15;
const PAPERBANANA_TIMEOUT_SECS: u64 = 120;
const TITLE_CHARS: usize = 80;
const PNG_EXTENSION: &str = "png";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_external(mut self, runner: ExternalRunner) -> Self {
        self.external = Some(runner);
        self
    }

    pub(super) fn opencli(&mut self, action: &Value) -> ActionOutcome {
        let args = opencli_args(action);
        if args.is_empty() {
            return continue_with(OPENCLI_NEEDS_ARGS.into());
        }
        let args = match parse_and_validate_args(&args) {
            Ok(args) => args,
            Err(error) => return continue_with(format!("opencli argument error: {error}")),
        };
        let Some(runner) = self.external.as_ref() else {
            return continue_with(EXTERNAL_UNAVAILABLE.into());
        };
        let timeout = action["timeout_secs"]
            .as_u64()
            .unwrap_or(OPENCLI_TIMEOUT_SECS);
        let args_text = args.join(" ");
        self.ui.log(&ui_text::render(
            ui_text::OPENCLI_LOG,
            &[("args", &args_text)],
        ));
        runner.spawn_opencli(args, timeout);
        ActionOutcome::Async
    }

    pub(super) fn paperbanana(&mut self, action: &Value) -> ActionOutcome {
        let request = PaperBananaRequest::from_action(action);
        if let Err(error) = request.validate() {
            return continue_with(format!(
                "paperbanana request error: {error} For the built-in path, call use_skill(\"paperbanana\") and render the figure with render_html."
            ));
        }
        let Some(runner) = self.external.clone() else {
            return continue_with(EXTERNAL_UNAVAILABLE.into());
        };
        let name = action["name"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string();
        let caption = request.caption.clone();
        let slug = normalize_output_slug(if name.is_empty() { &caption } else { &name });
        let png_path = match self.artifact_file(&slug) {
            Ok(file) => file.with_extension(PNG_EXTENSION),
            Err(error) => return continue_with(format!("paperbanana error: {error}")),
        };
        let title = if name.is_empty() {
            caption.trim().chars().take(TITLE_CHARS).collect()
        } else {
            name
        };
        let timeout = action["timeout_secs"]
            .as_u64()
            .unwrap_or(PAPERBANANA_TIMEOUT_SECS);
        self.ui.log(&ui_text::render(
            ui_text::PAPERBANANA_BACKGROUND_LOG,
            &[("slug", &slug)],
        ));
        let job = PaperBananaJob {
            title,
            caption,
            slug,
            png_path,
        };
        runner.spawn_paperbanana(job, request, timeout);
        ActionOutcome::Async
    }
}

fn continue_with(observation: String) -> ActionOutcome {
    ActionOutcome::Continue { observation }
}
