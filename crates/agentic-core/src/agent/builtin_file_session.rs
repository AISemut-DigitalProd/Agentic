use serde_json::Value;

use super::builtin_files::text;
use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::files::{DOWNLOADS_FOLDER, export_download};
use crate::ui_text;

pub const ADHOC_SESSION: &str = "adhoc";
pub const DEFAULT_PREVIEW_LINES: u64 = 20;
const EMPTY_LIST: &str = "[]";
pub const EXPORT_UNAVAILABLE: &str = "export_download is unavailable: no workspace is configured.";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn session_id(&self) -> String {
        self.state
            .run_file
            .as_ref()
            .and_then(|path| path.file_stem())
            .map(|stem| stem.to_string_lossy().into_owned())
            .filter(|stem| !stem.trim().is_empty())
            .unwrap_or_else(|| ADHOC_SESSION.to_string())
    }

    pub(super) fn list_workspace_files(&mut self) -> ActionOutcome {
        let session = self.session_id();
        let files = self
            .files
            .as_ref()
            .map(|files| files.list_workspace_files(&session))
            .unwrap_or_default();
        let observation =
            serde_json::to_string_pretty(&files).unwrap_or_else(|_| EMPTY_LIST.into());
        self.state.verified = true;
        self.ui.log(&ui_text::render(
            ui_text::LIST_WORKSPACE_FILES_LOG,
            &[("count", &files.len().to_string())],
        ));
        ActionOutcome::Continue { observation }
    }

    pub(super) fn read_file_preview(&mut self, action: &Value) -> ActionOutcome {
        let session = self.session_id();
        let filename = action["filename"]
            .as_str()
            .unwrap_or_else(|| text(action, "path"));
        let max_lines = action["max_lines"]
            .as_u64()
            .unwrap_or(DEFAULT_PREVIEW_LINES) as usize;
        let out = self.file_output(|files| {
            files.read_file_preview_as(&session, &session, filename, max_lines)
        });
        self.mark_verified_unless_error(&out);
        self.ui.log(&ui_text::render(
            ui_text::READ_FILE_PREVIEW_LOG,
            &[("filename", filename)],
        ));
        ActionOutcome::Continue { observation: out }
    }

    pub(super) fn export_download(&mut self, action: &Value) -> ActionOutcome {
        let path = text(action, "path");
        let name = text(action, "name");
        let observation = match self.files.as_ref() {
            Some(files) => {
                let home = files.roots.first().cloned().unwrap_or_default();
                export_download(&files.workspace, &home.join(DOWNLOADS_FOLDER), path, name)
            }
            None => EXPORT_UNAVAILABLE.to_string(),
        };
        self.ui.log(&ui_text::render(
            ui_text::EXPORT_DOWNLOAD_LOG,
            &[("path", path)],
        ));
        ActionOutcome::Continue { observation }
    }
}
