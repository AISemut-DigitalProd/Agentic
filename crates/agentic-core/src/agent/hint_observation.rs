use super::builtin_files::ERROR_PREFIX;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::files::append_hints;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn with_subdir_hints(&mut self, path: &str, observation: String) -> String {
        if observation.starts_with(ERROR_PREFIX) {
            return observation;
        }
        let Some(workspace) = self.files.as_ref().map(|files| files.workspace.clone()) else {
            return observation;
        };
        let hints = self.state.subdir_hints.hints_for(&workspace, path);
        append_hints(observation, hints)
    }
}
