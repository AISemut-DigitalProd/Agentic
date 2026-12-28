use super::continuation::Continuation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::replay_recorder::ReplayRecorder;
use super::runtime::AgentRuntime;
use crate::checkpoint::RunStore;
use crate::memory::MemoryStore;
use crate::skills::SkillLibrary;

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn with_continuation(mut self, continuation: Continuation) -> Self {
        self.continuation = continuation;
        self
    }

    pub fn with_run_store(mut self, runs: RunStore) -> Self {
        self.runs = Some(runs);
        self
    }

    pub fn with_replay(mut self, replay: ReplayRecorder) -> Self {
        self.replay = Some(replay);
        self
    }

    pub fn with_memory(mut self, memory: MemoryStore) -> Self {
        self.memory = Some(memory);
        self
    }

    pub fn with_skills(mut self, skills: SkillLibrary) -> Self {
        self.skills = Some(skills);
        self
    }

    pub fn with_default_skills(mut self) -> Self {
        self.seed_default_skills = true;
        self
    }

    pub fn with_base_prompt(mut self, base_prompt: String) -> Self {
        self.base_prompt = base_prompt;
        self
    }
}
