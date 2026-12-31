use std::collections::{HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::approval_pending::PendingApproval;
use super::background_review::ReviewTracker;
use super::history_summary::PendingSummary;
use super::milestones::Milestone;
use super::mixture_step::MixtureTracker;
use super::observation_store::ObservationStore;
use super::question::Question;
use super::repeat_guard::CallCounts;
use super::reply_slot::ReplySlot;
use super::run_origin::RunOrigin;
use super::run_steps::RunStep;
use super::script_approval::ScriptApprovalWait;
use super::script_bridge::ScriptReply;
use crate::approval::Grants;
use crate::files::SubdirHints;
use crate::guard::{EmptyReplyGuard, RetryBudget, ToolLoopGuard};
use crate::handoff::HandoffState;
use crate::llm::ToolCall;
use crate::todo::TodoStore;

pub const DEFAULT_MAX_STEPS: u32 = 90;
pub const DEFAULT_MAX_RUN_TOKENS: u64 = 3_000_000;
pub const FIRST_CYCLE: u32 = 1;

#[derive(Debug)]
pub struct AgentState {
    pub running: bool,
    pub paused: bool,
    pub messages: Vec<Value>,
    pub tool_queue: VecDeque<ToolCall>,
    pub active_tool_call_id: Option<String>,
    pub pending_at: Option<Instant>,
    pub stall: u32,
    pub step: u32,
    pub max_steps: u32,
    pub model_retries: u32,
    pub model_retry_waited: Duration,
    pub run_model_retries: u32,
    pub run_model_wait: Duration,
    pub model_failure: Option<String>,
    pub python_retries: u32,
    pub llm_in_flight: bool,
    pub awaiting_completion: bool,
    pub script_reply: Option<Sender<ScriptReply>>,
    pub script_approval: Option<ScriptApprovalWait>,
    pub collecting: u32,
    pub state_changed: bool,
    pub verified: bool,
    pub bad_models: Vec<String>,
    pub preferred_model: Option<String>,
    pub rotating_models: bool,
    pub run_input_tokens: u64,
    pub run_output_tokens: u64,
    pub question: Option<Question>,
    pub question_id: u64,
    pub milestones: Vec<Milestone>,
    pub todos: TodoStore,
    pub scratchpad: Vec<String>,
    pub verify_nagged: bool,
    pub denial_nagged: bool,
    pub failure_nagged: bool,
    pub promise_nagged: bool,
    pub async_tool: Option<String>,
    pub steering: Vec<String>,
    pub last_summary: String,
    pub final_answer: Option<String>,
    pub status_text: String,
    pub reply: ReplySlot,
    pub obs_store: ObservationStore,
    pub grants: Grants,
    pub pending_approval: Option<PendingApproval>,
    pub tool_loop: ToolLoopGuard,
    pub origin: RunOrigin,
    pub retry_budget: RetryBudget,
    pub blocked_sources: u32,
    pub failed_actions: Vec<String>,
    pub extra_system_context: String,
    pub last_expect: Option<String>,
    pub cycle: u32,
    pub task: String,
    pub run_file: Option<PathBuf>,
    pub active_handoff: Option<HandoffState>,
    pub handoff_notice: Option<String>,
    pub active_skills: Vec<String>,
    pub skill_touched: bool,
    pub skill_draft: Option<(String, String)>,
    pub failed_tool_traces: Vec<(String, String)>,
    pub succeeded_tool_names: Vec<String>,
    pub run_steps: Vec<RunStep>,
    pub delegates_pending: u32,
    pub checkpoint_warned: bool,
    pub loaded_tools: HashSet<String>,
    pub denied_actions: HashSet<String>,
    pub call_counts: CallCounts,
    pub pending_summary: Option<PendingSummary>,
    pub empty_replies: EmptyReplyGuard,
    pub review: ReviewTracker,
    pub subdir_hints: SubdirHints,
    pub mixture: MixtureTracker,
    pub plan_mode: bool,
    pub stop_hook_retries: u32,
}

impl AgentState {
    pub fn reset_model_retry_streak(&mut self) {
        self.model_retries = 0;
        self.model_retry_waited = Duration::ZERO;
    }
}

impl Default for AgentState {
    fn default() -> Self {
        Self {
            running: false,
            paused: false,
            messages: Vec::new(),
            tool_queue: VecDeque::new(),
            active_tool_call_id: None,
            pending_at: None,
            stall: 0,
            step: 0,
            max_steps: DEFAULT_MAX_STEPS,
            model_retries: 0,
            model_retry_waited: Duration::ZERO,
            run_model_retries: 0,
            run_model_wait: Duration::ZERO,
            model_failure: None,
            python_retries: 0,
            llm_in_flight: false,
            awaiting_completion: false,
            script_reply: None,
            script_approval: None,
            collecting: 0,
            state_changed: false,
            verified: false,
            bad_models: Vec::new(),
            preferred_model: None,
            rotating_models: false,
            run_input_tokens: 0,
            run_output_tokens: 0,
            question: None,
            question_id: 0,
            milestones: Vec::new(),
            todos: TodoStore::new(),
            scratchpad: Vec::new(),
            verify_nagged: false,
            denial_nagged: false,
            failure_nagged: false,
            promise_nagged: false,
            async_tool: None,
            steering: Vec::new(),
            last_summary: String::new(),
            final_answer: None,
            status_text: String::new(),
            reply: ReplySlot::default(),
            obs_store: ObservationStore::default(),
            grants: Grants::default(),
            pending_approval: None,
            tool_loop: ToolLoopGuard::default(),
            origin: RunOrigin::default(),
            retry_budget: RetryBudget::default(),
            blocked_sources: 0,
            failed_actions: Vec::new(),
            extra_system_context: String::new(),
            last_expect: None,
            cycle: FIRST_CYCLE,
            task: String::new(),
            run_file: None,
            active_handoff: None,
            handoff_notice: None,
            active_skills: Vec::new(),
            skill_touched: false,
            skill_draft: None,
            failed_tool_traces: Vec::new(),
            succeeded_tool_names: Vec::new(),
            run_steps: Vec::new(),
            delegates_pending: 0,
            checkpoint_warned: false,
            loaded_tools: HashSet::new(),
            denied_actions: HashSet::new(),
            call_counts: CallCounts::default(),
            pending_summary: None,
            empty_replies: EmptyReplyGuard::default(),
            review: ReviewTracker::default(),
            subdir_hints: SubdirHints::default(),
            mixture: MixtureTracker::default(),
            plan_mode: false,
            stop_hook_retries: 0,
        }
    }
}
