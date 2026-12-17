use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::files::{FileTools, format_hits};

pub const FILES_UNAVAILABLE: &str = "File tools are not configured.";
pub const DEFAULT_FIND_LIMIT: u64 = 50;
const ERROR_PREFIX: &str = "Error:";
const CURRENT_DIR: &str = ".";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_files(mut self, files: FileTools) -> Self {
        self.files = Some(files);
        self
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

    pub(super) fn read_file(&mut self, action: &Value) -> ActionOutcome {
        let path = text(action, "path");
        let start = line_number(action, "start_line");
        let end = line_number(action, "end_line");
        let out = self.file_output(|files| files.read_file(path, start, end));
        self.mark_verified_unless_error(&out);
        self.ui.log(&format!("📖 read_file: {path}"));
        ActionOutcome::Continue { observation: out }
    }

    pub(super) fn list_dir(&mut self, action: &Value) -> ActionOutcome {
        let path = action["path"].as_str().unwrap_or(CURRENT_DIR);
        let out = self.file_output(|files| files.list_dir(path));
        self.ui.log(&format!("📁 list_dir: {path}"));
        ActionOutcome::Continue { observation: out }
    }

    pub(super) fn search_files(&mut self, action: &Value) -> ActionOutcome {
        let query = text(action, "query");
        let path = action["path"].as_str().unwrap_or(CURRENT_DIR);
        let out = self.file_output(|files| files.search_files(query, path));
        self.ui.log(&format!("🔍 search_files: {query}"));
        ActionOutcome::Continue { observation: out }
    }

    pub(super) fn find_files(&mut self, action: &Value) -> ActionOutcome {
        let query = text(action, "query");
        let path = action["path"].as_str();
        let limit = action["limit"].as_u64().unwrap_or(DEFAULT_FIND_LIMIT) as usize;
        let out = self.file_output(|files| {
            let hits = files.find_files(query, path, limit)?;
            Ok(format_hits(query, &hits))
        });
        self.ui.log(&format!("🔎 find_files: {query}"));
        ActionOutcome::Continue { observation: out }
    }

    pub(super) fn write_file(&mut self, action: &Value) -> ActionOutcome {
        let path = text(action, "path");
        let content = text(action, "content");
        let out = self.file_output(|files| files.write_file(path, content));
        self.ui.log(&format!("💾 write_file: {path}"));
        ActionOutcome::Continue { observation: out }
    }

    pub(super) fn patch_file(&mut self, action: &Value) -> ActionOutcome {
        let path = text(action, "path");
        let target = text(action, "target");
        let replacement = text(action, "replacement");
        let out = self.file_output(|files| files.patch_file(path, target, replacement));
        self.ui.log(&format!("🩹 patch_file: {path}"));
        ActionOutcome::Continue { observation: out }
    }

    pub(super) fn organize_files(&mut self, action: &Value) -> ActionOutcome {
        let op = action["op"]
            .as_str()
            .or_else(|| action["operation"].as_str())
            .unwrap_or_default();
        let from = text(action, "from");
        let to = text(action, "to");
        let overwrite = action["overwrite"].as_bool().unwrap_or(false);
        let out = self.file_output(|files| files.organize_files(op, from, to, overwrite));
        self.ui.log(&format!("🗂 organize_files: {op}"));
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

fn line_number(action: &Value, key: &str) -> Option<usize> {
    action[key].as_u64().map(|number| number as usize)
}
