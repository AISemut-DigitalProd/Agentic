use std::time::Duration;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::render_outputs::OutputDraft;
use super::runtime::AgentRuntime;
use crate::openui::render_openui_html;
use crate::output::{inline_chart_libraries, merge_append_html, normalize_output_slug};
use crate::ui_text;

const RENDER_SETTLE: Duration = Duration::from_millis(1400);
const DEFAULT_NAME: &str = "artifact";
const APPEND_MODE: &str = "append";
const HTML_SUMMARY: &str = "HTML preview ready — click to open the output pane.";
const OPENUI_SUMMARY: &str = "Interactive OpenUI report ready — click to preview.";
const OPENUI_PREFIX: &str = "openui-";
const HTML_TOOL: &str = "render_html";
const OPENUI_TOOL: &str = "render_openui";
const SELF_JUDGE_LABEL: &str = "\n\nSELF-JUDGE: ";
const BROKEN_LABEL: &str = "\n\nTHE CARD IS BROKEN: the user sees a defective result. Fix it and render again under the same name before you answer; do not describe it as finished.";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn render_html(&mut self, action: &Value) -> ActionOutcome {
        let Some(html) = action["html"].as_str() else {
            self.ui.log(ui_text::RENDER_HTML_WITHOUT_HTML_LOG);
            return continue_with("render_html failed: missing html".into());
        };
        let name = action["name"].as_str().unwrap_or(DEFAULT_NAME);
        let slug = normalize_output_slug(name);
        let append = action["mode"].as_str() == Some(APPEND_MODE)
            || action["append"].as_bool() == Some(true);
        let file = match self.artifact_file(&slug) {
            Ok(file) => file,
            Err(error) => return continue_with(format!("render_html failed: {error}")),
        };
        let existing = std::fs::read_to_string(&file).unwrap_or_default();
        let final_html = if append && !existing.trim().is_empty() {
            match merge_append_html(&existing, html) {
                Ok(merged) => merged,
                Err(error) => {
                    self.note_tool_failure(HTML_TOOL, &error);
                    self.ui.log(&ui_text::render(
                        ui_text::RENDER_HTML_APPEND_REJECTED_LOG,
                        &[("error", &error)],
                    ));
                    return continue_with(format!(
                        "render_html append failed: {error}. Send a smaller slide chunk and reuse the same name so the deck stays in one card."
                    ));
                }
            }
        } else {
            html.to_string()
        };
        let final_html = inline_chart_libraries(&final_html);
        if let Err(error) = self.write_artifact(&file, &final_html) {
            self.note_tool_failure(HTML_TOOL, &error);
            self.ui.log(&ui_text::render(
                ui_text::RENDER_HTML_FAILED_LOG,
                &[("error", &error)],
            ));
            return continue_with(format!("render_html failed: {error}"));
        }
        let verdict = self.self_judge("html", &final_html);
        let summary = summary_or(action, HTML_SUMMARY);
        let draft = OutputDraft {
            slug: &slug,
            title: name,
            kind: "html",
            summary: &summary,
            path: &file,
        };
        let revision = self.publish_output(draft);
        self.state.verified = !verdict.broken;
        self.note_tool_success(HTML_TOOL);
        self.ui.log(&ui_text::render(
            ui_text::RENDER_HTML_LOG,
            &[("path", &file.display().to_string())],
        ));
        let mut observation = format!(
            "render_html OK: card '{name}' is revision v{revision} ({}). The output card is displayed inline in AISemut (no new browser tab was opened); reusing the same name updates this same card in place.",
            file.display()
        );
        if let Some(hint) = verdict.repair_hint {
            observation.push_str(&format!(
                "{SELF_JUDGE_LABEL}{hint} Repair in place with render_html (name: \"{name}\", mode: \"replace\")."
            ));
        }
        if verdict.broken {
            observation.push_str(BROKEN_LABEL);
        }
        settle(observation)
    }

    pub(super) fn render_openui(&mut self, action: &Value) -> ActionOutcome {
        let (title, html) = match render_openui_html(action) {
            Ok(rendered) => rendered,
            Err(error) => {
                self.note_tool_failure(OPENUI_TOOL, &error);
                self.ui.log(&ui_text::render(
                    ui_text::RENDER_OPENUI_FAILED_LOG,
                    &[("error", &error)],
                ));
                return continue_with(format!(
                    "render_openui failed: {error}\nFix the OpenUI JSON spec (a JSON object with a non-empty `components` array) and retry."
                ));
            }
        };
        let slug = format!("{OPENUI_PREFIX}{}", normalize_output_slug(&title));
        let written = self
            .artifact_file(&slug)
            .and_then(|file| self.write_artifact(&file, &html).map(|()| file));
        let file = match written {
            Ok(file) => file,
            Err(error) => {
                self.note_tool_failure(OPENUI_TOOL, &error);
                self.ui.log(&ui_text::render(
                    ui_text::RENDER_OPENUI_FAILED_LOG,
                    &[("error", &error)],
                ));
                return continue_with(format!(
                    "render_openui failed to write the artifact: {error}. Fix the OpenUI JSON spec and retry."
                ));
            }
        };
        let verdict = self.self_judge("openui", &html);
        let summary = summary_or(action, OPENUI_SUMMARY);
        let draft = OutputDraft {
            slug: &slug,
            title: &title,
            kind: "openui",
            summary: &summary,
            path: &file,
        };
        let revision = self.publish_output(draft);
        self.state.verified = !verdict.broken;
        self.note_tool_success(OPENUI_TOOL);
        self.ui.log(&ui_text::render(
            ui_text::RENDER_OPENUI_LOG,
            &[("title", &title)],
        ));
        let mut observation = format!(
            "render_openui OK: '{title}' is displayed as an interactive OpenUI card (revision v{revision}) in AISemut main view (no new browser tab was opened). Revising with the same title updates this same card in place."
        );
        if let Some(hint) = verdict.repair_hint {
            observation.push_str(&format!("{SELF_JUDGE_LABEL}{hint}"));
        }
        if verdict.broken {
            observation.push_str(BROKEN_LABEL);
        }
        settle(observation)
    }
}

fn summary_or(action: &Value, fallback: &str) -> String {
    action["summary"]
        .as_str()
        .filter(|summary| !summary.trim().is_empty())
        .unwrap_or(fallback)
        .to_string()
}

fn continue_with(observation: String) -> ActionOutcome {
    ActionOutcome::Continue { observation }
}

fn settle(observation: String) -> ActionOutcome {
    ActionOutcome::Wait {
        observation,
        delay: RENDER_SETTLE,
    }
}
