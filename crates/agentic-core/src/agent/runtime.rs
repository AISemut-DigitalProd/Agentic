use std::mem;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::automation::Automation;
use super::code_runner::CodeRunner;
use super::completion::CompletionEvent;
pub use super::continuation::Continuation;
use super::harness_hooks::HarnessSetup;
use super::mcp_runner::McpRunner;
use super::memory_embedder::MemoryEmbedder;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::replay_recorder::ReplayRecorder;
use super::safeguards::Safeguards;
use super::script_runner::ScriptRunner;
use super::smart_consent::SmartApproval;
use super::state::AgentState;
use super::status::set_status;
use crate::approval::Approvals;
use crate::background_process::ProcessRegistry;
use crate::checkpoint::{RunStore, ShadowCheckpoints};
use crate::cli_agents::CliAgentRunner;
use crate::delegate::{BackgroundDelegates, DelegateRunner};
use crate::documents::DocumentService;
use crate::external::{AudioTranscriber, ExternalRunner};
use crate::fibo::FiboRunner;
use crate::files::FileTools;
use crate::goals::GoalBoard;
use crate::hot_bookmarks::HotBookmarks;
use crate::mcp::McpConfig;
use crate::memory::MemoryStore;
use crate::output::AgentOutput;
use crate::replay::FileSnapshot;
use crate::scheduler::{ClockPort, Scheduler, UtcClock};
use crate::skills::SkillLibrary;
use crate::tool_registry::LiveTools;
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
    pub(super) token_budget: u64,
    pub(super) base_prompt: String,
    pub(super) continuation: Continuation,
    pub(super) runs: Option<RunStore>,
    pub(super) memory: Option<MemoryStore>,
    pub(super) skills: Option<SkillLibrary>,
    pub(super) seed_default_skills: bool,
    pub(super) embedder: Option<MemoryEmbedder>,
    pub(super) mcp_config: Option<McpConfig>,
    pub(super) mcp: Option<McpRunner>,
    pub(super) live_tools: LiveTools,
    pub(super) files: Option<FileTools>,
    pub(super) code: Option<CodeRunner>,
    pub(super) script: Option<ScriptRunner>,
    pub(super) processes: Option<ProcessRegistry>,
    pub(super) outputs: Vec<AgentOutput>,
    pub(super) harness: Option<HarnessSetup>,
    pub(super) scheduler: Option<Scheduler>,
    pub(super) automation: Automation,
    pub(super) last_schedule_check: u64,
    pub(super) delegate: Option<DelegateRunner>,
    pub(super) background: Option<BackgroundDelegates>,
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
    pub(super) replay: Option<ReplayRecorder>,
    pub(super) replay_files: Vec<FileSnapshot>,
    pub(super) safeguards: Safeguards,
    pub(super) clock: Arc<dyn ClockPort>,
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
            token_budget: super::state::DEFAULT_MAX_RUN_TOKENS,
            base_prompt: String::new(),
            continuation: Continuation::default(),
            runs: None,
            memory: None,
            skills: None,
            seed_default_skills: false,
            embedder: None,
            mcp_config: None,
            mcp: None,
            live_tools: LiveTools::default(),
            files: None,
            code: None,
            script: None,
            processes: None,
            outputs: Vec::new(),
            harness: None,
            scheduler: None,
            automation: Automation::default(),
            last_schedule_check: 0,
            delegate: None,
            background: None,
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
            replay: None,
            replay_files: Vec::new(),
            safeguards: Safeguards::default(),
            clock: Arc::new(UtcClock),
        }
    }

    pub fn live_tools(&self) -> LiveTools {
        self.live_tools.clone()
    }

    pub fn llm(&self) -> &L {
        &self.llm
    }

    pub fn start(&mut self, extra_context: &str, task: &str, now: Instant) {
        self.run_serial = self.run_serial.wrapping_add(1);
        self.llm.cancel_in_flight();
        if let Some(script) = &self.script {
            script.cancel_active();
        }
        self.stop_background_processes();
        if let Some(code) = &self.code {
            code.cancel_active();
        }
        if self.seed_default_skills
            && let Some(skills) = &self.skills
        {
            skills.ensure_default_skills();
        }
        self.begin_automation_run();
        self.begin_replay();
        let mut messages = self.carry_thread(task);
        messages.extend(self.background_turn_messages());
        messages.push(self.task_message(task));
        self.state = AgentState {
            max_steps: self.state.max_steps,
            plan_mode: self.state.plan_mode,
            todos: mem::take(&mut self.state.todos),
            messages,
            extra_system_context: self.knowledge_context(extra_context, task),
            task: task.to_string(),
            running: true,
            pending_at: Some(now),
            ..AgentState::default()
        };
        self.new_run_file();
        self.apply_session_start_hooks();
        self.log_orchestration();
        self.refresh_system_prompt();
        set_status(&mut self.state, &self.ui, RUNNING_STATUS);
    }
}
