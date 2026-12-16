use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;

const SECTION_GAP: &str = "\n\n";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn knowledge_context(&self, extra_context: &str) -> String {
        let memory = self.memory_block();
        if memory.is_empty() {
            return extra_context.to_string();
        }
        [memory, extra_context.to_string()]
            .into_iter()
            .filter(|section| !section.trim().is_empty())
            .map(|section| section.trim_end().to_string())
            .collect::<Vec<_>>()
            .join(SECTION_GAP)
    }

    fn memory_block(&self) -> String {
        self.memory
            .as_ref()
            .map(|memory| memory.prompt_block())
            .unwrap_or_default()
    }
}
