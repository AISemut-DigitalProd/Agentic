use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::files::{FileTools, format_hits};
use crate::ui_text;

pub const FILES_UNAVAILABLE: &str = "File tools are not configured.";
pub const DEFAULT_FIND_LIMIT: u64 = 50;
pub(super) const ERROR_PREFIX: &str = "Error:";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_files(mut self, files: FileTools) -> Self {
        self.files = Some(files);
        self
    }

    pub fn set_workspace_dir(&mut self, dir: std::path::PathBuf) {
        if let Some(files) = self.files.as_mut() {
            files.workspace = dir;
        }
    }

    pub(super) fn file_output(
        &self,
        run: impl FnOnce(&FileTools) -> Result<String, String>,
    ) -> String {
        let result = match self.files.as_ref() {
            Some(files) => run(files),
            None => Err(FILES_UNAVAILABLE.to_string()),
        };
        result.unwrap_or_else(|error| format!("{ERROR_PREFIX} {error}"))
    }

    pub(super) fn find_files(&mut self, action: &Value) -> ActionOutcome {
        let query = text(action, "query");
        let path = action["path"].as_str();
        let limit = action["limit"].as_u64().unwrap_or(DEFAULT_FIND_LIMIT) as usize;
        let out = self.file_output(|files| {
            let hits = files.find_files(query, path, limit)?;
            Ok(format_hits(query, &hits))
        });
        self.ui.log(&ui_text::render(
            ui_text::FIND_FILES_LOG,
            &[("query", query)],
        ));
        ActionOutcome::Continue { observation: out }
    }

    pub(super) fn write_file(&mut self, action: &Value) -> ActionOutcome {
        let path = text(action, "path");
        self.checkpoint_before_write(&[path]);
        self.ui.before_file_change(&[path], "write");
        let content = text(action, "content");
        let agent = self.session_id();
        let out = self.file_output(|files| files.write_file_as(&agent, path, content));
        let ok = !out.starts_with(ERROR_PREFIX);
        let out = self.with_subdir_hints(path, out);
        if ok {
            self.state.state_changed = true;
            self.state.verified = false;
            self.state.verify_nagged = false;
            self.ui.file_changed(path, Some(content), "write");
        }
        self.ui
            .log(&ui_text::render(ui_text::WRITE_FILE_LOG, &[("path", path)]));
        ActionOutcome::Continue { observation: out }
    }

    pub(super) fn patch_file(&mut self, action: &Value) -> ActionOutcome {
        let path = text(action, "path");
        self.checkpoint_before_write(&[path]);
        self.ui.before_file_change(&[path], "patch");
        let target = text(action, "target");
        let replacement = text(action, "replacement");
        let agent = self.session_id();
        let out = self.file_output(|files| files.patch_file_as(&agent, path, target, replacement));
        let ok = !out.starts_with(ERROR_PREFIX);
        let out = self.with_subdir_hints(path, out);
        if ok {
            self.state.state_changed = true;
            self.state.verified = false;
            self.state.verify_nagged = false;
            self.ui.file_changed(path, None, "patch");
        }
        self.ui
            .log(&ui_text::render(ui_text::PATCH_FILE_LOG, &[("path", path)]));
        ActionOutcome::Continue { observation: out }
    }

    pub(super) fn organize_files(&mut self, action: &Value) -> ActionOutcome {
        let op = action["op"]
            .as_str()
            .or_else(|| action["operation"].as_str())
            .unwrap_or_default();
        let from = text(action, "from");
        let to = text(action, "to");
        self.checkpoint_before_write(&[from, to]);
        self.ui.before_file_change(&[from, to], "organize");
        let overwrite = action["overwrite"].as_bool().unwrap_or(false);
        let out = self.file_output(|files| files.organize_files(op, from, to, overwrite));
        self.ui
            .log(&ui_text::render(ui_text::ORGANIZE_FILES_LOG, &[("op", op)]));
        ActionOutcome::Continue { observation: out }
    }

    pub(super) fn mark_verified_unless_error(&mut self, out: &str) {
        if !out.starts_with(ERROR_PREFIX) {
            self.state.verified = true;
        }
    }
}

pub(super) fn text<'a>(action: &'a Value, key: &str) -> &'a str {
    action[key].as_str().unwrap_or_default()
}
