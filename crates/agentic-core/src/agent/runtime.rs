use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::code_runner::CodeRunner;
use super::completion::CompletionEvent;
pub use super::continuation::Continuation;
use super::harness_hooks::HarnessSetup;
use super::mcp_runner::McpRunner;
use super::memory_embedder::MemoryEmbedder;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::script_runner::ScriptRunner;
use super::smart_consent::SmartApproval;
use super::state::AgentState;
use super::status::set_status;
use crate::approval::Approvals;
use crate::checkpoint::{RunStore, ShadowCheckpoints};
use crate::cli_agents::CliAgentRunner;
use crate::delegate::DelegateRunner;
use crate::documents::DocumentService;
use crate::external::{AudioTranscriber, ExternalRunner};
use crate::fibo::FiboRunner;
use crate::files::FileTools;
use crate::goals::GoalBoard;
use crate::hot_bookmarks::HotBookmarks;
use crate::mcp::McpConfig;
use crate::memory::MemoryStore;
use crate::output::AgentOutput;
use crate::scheduler::{ScheduledJobExecutor, Scheduler};
use crate::skills::SkillLibrary;
use crate::watch::WatchService;

pub const TICK_INTERVAL: Duration = Duration::from_millis(500);
pub const STREAM_FLUSH_INTERVAL: Duration = Duration::from_millis(100);
pub const STALL_TICK_LIMIT: u32 = 20;

pub(super) use crate::ui_text::RUNNING_STATUS;

pub struct AgentRuntime<E: ActionExecutor, L: LlmPort, U: AgentUi> {
    pub state: AgentState,
    pub(super) executor: E,
    pub(super) llm: L,
    pub(super) ui: U,
    pub(super) completions: Receiver<CompletionEvent>,
    pub(super) approvals: Approvals,
    pub(super) context_compress: bool,
    pub(super) base_prompt: String,
    pub(super) continuation: Continuation,
    pub(super) runs: Option<RunStore>,
    pub(super) memory: Option<MemoryStore>,
    pub(super) skills: Option<SkillLibrary>,
    pub(super) seed_default_skills: bool,
    pub(super) embedder: Option<MemoryEmbedder>,
    pub(super) mcp_config: Option<McpConfig>,
    pub(super) mcp: Option<McpRunner>,
    pub(super) files: Option<FileTools>,
    pub(super) code: Option<CodeRunner>,
    pub(super) script: Option<ScriptRunner>,
    pub(super) outputs: Vec<AgentOutput>,
    pub(super) harness: Option<HarnessSetup>,
    pub(super) scheduler: Option<Scheduler>,
    pub(super) job_executor: Option<Arc<dyn ScheduledJobExecutor>>,
    pub(super) last_schedule_check: u64,
    pub(super) delegate: Option<DelegateRunner>,
    pub(super) run_serial: u64,
    pub(super) hot_bookmarks: Option<HotBookmarks>,
    pub(super) fibo: Option<FiboRunner>,
    pub(super) external: Option<ExternalRunner>,
    pub(super) cli_agents: Option<CliAgentRunner>,
    pub(super) thread_history: Vec<Value>,
    pub(super) attached_image: Option<String>,
    pub(super) smart: Option<SmartApproval>,
    pub(super) transcriber: Option<Arc<dyn AudioTranscriber>>,
    pub(super) watch: Option<WatchService>,
    pub(super) documents: Option<DocumentService>,
    pub(super) shadow: Option<Arc<ShadowCheckpoints>>,
    pub(super) goals: Option<GoalBoard>,
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn new(executor: E, llm: L, ui: U, completions: Receiver<CompletionEvent>) -> Self {
        Self {
            state: AgentState::default(),
            executor,
            llm,
            ui,
            completions,
            approvals: Approvals::default(),
            context_compress: true,
            base_prompt: String::new(),
            continuation: Continuation::default(),
            runs: None,
            memory: None,
            skills: None,
            seed_default_skills: false,
            embedder: None,
            mcp_config: None,
            mcp: None,
            files: None,
            code: None,
            script: None,
            outputs: Vec::new(),
            harness: None,
            scheduler: None,
            job_executor: None,
            last_schedule_check: 0,
            delegate: None,
            run_serial: 0,
            hot_bookmarks: None,
            fibo: None,
            external: None,
            cli_agents: None,
            thread_history: Vec::new(),
            attached_image: None,
            smart: None,
            transcriber: None,
            watch: None,
            documents: None,
            shadow: None,
            goals: None,
        }
    }

    pub fn with_continuation(mut self, continuation: Continuation) -> Self {
        self.continuation = continuation;
        self
    }

    pub fn with_run_store(mut self, runs: RunStore) -> Self {
        self.runs = Some(runs);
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

    pub fn llm(&self) -> &L {
        &self.llm
    }

    pub fn start(&mut self, extra_context: &str, task: &str, now: Instant) {
        self.run_serial = self.run_serial.wrapping_add(1);
        if let Some(script) = &self.script {
            script.cancel_active();
        }
        if let Some(code) = &self.code {
            code.cancel_active();
        }
        if self.seed_default_skills
            && let Some(skills) = &self.skills
        {
            skills.ensure_default_skills();
        }
        let mut messages = self.carry_thread(task);
        messages.push(self.task_message(task));
        self.state = AgentState {
            max_steps: self.state.max_steps,
            messages,
            extra_system_context: self.knowledge_context(extra_context, task),
            task: task.to_string(),
            running: true,
            pending_at: Some(now),
            ..AgentState::default()
        };
        self.new_run_file();
        self.log_orchestration();
        self.refresh_system_prompt();
        set_status(&mut self.state, &self.ui, RUNNING_STATUS);
    }
}
