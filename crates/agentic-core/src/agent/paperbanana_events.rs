use std::path::PathBuf;
use std::time::Instant;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::render_outputs::OutputDraft;
use super::runtime::AgentRuntime;
use crate::external::{PaperBananaJob, PaperBananaOutcome, wrap_png_gallery_html};
use crate::ui_text::{self, PAPERBANANA_LOG};

const TOOL: &str = "paperbanana";
const NOT_INSTALLED: &str = "not installed";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn accept_paperbanana(&mut self, outcome: PaperBananaOutcome, now: Instant) {
        if !self.state.running && !self.state.awaiting_completion {
            return;
        }
        self.state.awaiting_completion = false;
        let observation = match outcome.result {
            Ok(pngs) => self.publish_gallery(&outcome.job, &pngs),
            Err(error) => {
                self.note_tool_failure(TOOL, &error);
                failure_message(&error)
            }
        };
        self.apply_outcome(ActionOutcome::Continue { observation }, now);
    }

    fn publish_gallery(&mut self, job: &PaperBananaJob, pngs: &[PathBuf]) -> String {
        let html = match wrap_png_gallery_html(&job.title, &job.caption, pngs) {
            Ok(html) => html,
            Err(error) => {
                self.note_tool_failure(TOOL, &error);
                return format!(
                    "paperbanana gallery error: {error}. Use use_skill(\"paperbanana\") and render_html to ship the built-in 5-stage SVG pipeline instead."
                );
            }
        };
        let written = self
            .artifact_file(&job.slug)
            .and_then(|file| self.write_artifact(&file, &html).map(|()| file));
        let file = match written {
            Ok(file) => file,
            Err(error) => {
                self.note_tool_failure(TOOL, &error);
                return format!(
                    "paperbanana gallery write failed: {error}. Do not retry blindly; use use_skill(\"paperbanana\") and render_html for the built-in SVG pipeline."
                );
            }
        };
        let summary = format!(
            "PaperBanana figure ready ({} PNG candidate(s)) — academic framing, zoom, and PNG download.",
            pngs.len()
        );
        let draft = OutputDraft {
            slug: &job.slug,
            title: &job.title,
            kind: "diagram",
            summary: &summary,
            path: &file,
        };
        let revision = self.publish_output(draft);
        self.state.verified = true;
        self.note_tool_success(TOOL);
        self.ui.log(&ui_text::render(
            PAPERBANANA_LOG,
            &[("path", &file.display().to_string())],
        ));
        let files: Vec<String> = pngs.iter().map(|path| path.display().to_string()).collect();
        format!(
            "paperbanana OK: {} PNG candidate(s) wrapped into the '{}' diagram card (revision v{revision}) in the right-side Output Pane. PNG files: {}. Reusing the same name updates this card in place.",
            pngs.len(),
            job.title,
            files.join(", ")
        )
    }
}

fn failure_message(error: &str) -> String {
    if error.contains(NOT_INSTALLED) {
        return format!(
            "paperbanana unavailable: {error} Do not retry paperbanana. Immediately call use_skill(\"paperbanana\") and execute the built-in 5-stage PaperBanana SVG pipeline via render_html (name it like the requested figure)."
        );
    }
    format!(
        "paperbanana error: {error}. Fix the request or fall back to the built-in 5-stage SVG pipeline via use_skill(\"paperbanana\") + render_html."
    )
}
