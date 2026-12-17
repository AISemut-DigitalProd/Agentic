use serde_json::Value;

use super::builtin::builtin_name;
use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn try_extra_builtin(&mut self, action: &Value) -> Option<ActionOutcome> {
        let outcome = match builtin_name(action) {
            "read_file" => self.read_file(action),
            "write_file" => self.write_file(action),
            "patch_file" => self.patch_file(action),
            "list_dir" => self.list_dir(action),
            "search_files" => self.search_files(action),
            "find_files" => self.find_files(action),
            "organize_files" => self.organize_files(action),
            "list_workspace_files" => self.list_workspace_files(),
            "read_file_preview" => self.read_file_preview(action),
            "export_download" => self.export_download(action),
            "render_html" => self.render_html(action),
            "render_openui" => self.render_openui(action),
            "run_code" => self.run_code(action),
            "execute_python" => self.execute_python(action),
            "execute_rust" => self.execute_rust(action),
            "schedule" => self.schedule(action),
            "delegate_task" => self.delegate_task(action),
            "hot_bookmark_add" => self.hot_bookmark_add(action),
            "hot_bookmark_categories" => self.hot_bookmark_categories(),
            "vector_tools" => self.vector_tools(action),
            "fibo" => self.fibo(action),
            "opencli" => self.opencli(action),
            "paperbanana" => self.paperbanana(action),
            _ => return None,
        };
        Some(outcome)
    }
}
