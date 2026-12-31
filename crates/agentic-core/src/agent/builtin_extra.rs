use serde_json::Value;

use super::builtin::builtin_name;
use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::tools::PATH_SCOPED_READERS;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn try_extra_builtin(&mut self, action: &Value) -> Option<ActionOutcome> {
        let name = builtin_name(action);
        if PATH_SCOPED_READERS.contains(&name) {
            return Some(self.run_reader(name, action));
        }
        let outcome = match name {
            "write_file" => self.write_file(action),
            "patch_file" => self.patch_file(action),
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
            "run_script" => self.run_script(action),
            "shell_start" => self.shell_start(action),
            "shell_output" => self.shell_output(action),
            "shell_kill" => self.shell_kill(action),
            "schedule" => self.schedule(action),
            "watch_page" => self.watch_page(action),
            "rollback" => self.rollback_files(action),
            "goal_board" => self.goal_board(action),
            "delegate_task" => self.delegate_task(action),
            "hot_bookmark_add" => self.hot_bookmark_add(action),
            "hot_bookmark_categories" => self.hot_bookmark_categories(),
            "vector_tools" => self.vector_tools(action),
            "fibo" => self.fibo(action),
            "opencli" => self.opencli(action),
            "ask_cli_agent" => self.ask_cli_agent(action),
            "paperbanana" => self.paperbanana(action),
            "transcribe_tab" => self.transcribe_tab(action),
            "read_document" => self.read_document(action),
            "generate_image" => self.generate_image(action),
            _ => return None,
        };
        Some(outcome)
    }
}
