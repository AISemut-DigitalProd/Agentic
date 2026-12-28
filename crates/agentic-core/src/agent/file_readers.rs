use serde_json::Value;

use super::builtin_files::{ERROR_PREFIX, FILES_UNAVAILABLE, text};
use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::files::FileTools;
use crate::safety::fence_untrusted_content;
use crate::tools::{LIST_DIR, READ_FILE, SEARCH_FILES};
use crate::ui_text;

const CURRENT_DIR: &str = ".";
const PATH_KEY: &str = "path";
const QUERY_KEY: &str = "query";
const START_LINE_KEY: &str = "start_line";
const END_LINE_KEY: &str = "end_line";
const UNKNOWN_READER: &str = "unknown file reader";
const FILE_LABEL: &str = "file";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn run_reader(&mut self, name: &str, action: &Value) -> ActionOutcome {
        let agent = self.session_id();
        let out = match self.files.as_ref() {
            Some(files) => reader_output(files, &agent, name, action),
            None => format!("{ERROR_PREFIX} {FILES_UNAVAILABLE}"),
        };
        self.settle_reader(name, action, out)
    }

    pub(super) fn settle_reader(
        &mut self,
        name: &str,
        action: &Value,
        out: String,
    ) -> ActionOutcome {
        let out = self.with_subdir_hints(scope(action), out);
        match name {
            READ_FILE => {
                self.mark_verified_unless_error(&out);
                self.ui.log(&ui_text::render(
                    ui_text::READ_FILE_LOG,
                    &[("path", text(action, PATH_KEY))],
                ));
            }
            LIST_DIR => self.ui.log(&ui_text::render(
                ui_text::LIST_DIR_LOG,
                &[("path", scope(action))],
            )),
            _ => self.ui.log(&ui_text::render(
                ui_text::SEARCH_FILES_LOG,
                &[("query", text(action, QUERY_KEY))],
            )),
        }
        ActionOutcome::Continue { observation: out }
    }
}

pub(super) fn reader_output(files: &FileTools, agent: &str, name: &str, action: &Value) -> String {
    let result = match name {
        READ_FILE => files.read_file_as(
            agent,
            text(action, PATH_KEY),
            line_number(action, START_LINE_KEY),
            line_number(action, END_LINE_KEY),
        ),
        LIST_DIR => files.list_dir(scope(action)),
        SEARCH_FILES => files.search_files(text(action, QUERY_KEY), scope(action)),
        _ => Err(UNKNOWN_READER.to_string()),
    };
    match result {
        Ok(content) => fence_untrusted_content(FILE_LABEL, &content),
        Err(error) => format!("{ERROR_PREFIX} {error}"),
    }
}

fn scope(action: &Value) -> &str {
    action[PATH_KEY].as_str().unwrap_or(CURRENT_DIR)
}

fn line_number(action: &Value, key: &str) -> Option<usize> {
    action[key].as_u64().map(|number| number as usize)
}
