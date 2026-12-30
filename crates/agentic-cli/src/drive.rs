use std::sync::mpsc;
use std::time::{Duration, Instant};

use agentic_core::agent::{AgentRuntime, CodeRunner, Continuation, LlmPort};
use agentic_core::approval::Approvals;
use agentic_core::checkpoint::RunStore;
use agentic_core::files::FileTools;
use agentic_core::memory::MemoryStore;
use agentic_core::prompt::base_prompt;
use agentic_core::settings::{AgentSettings, AppPaths, home_dir};
use agentic_core::skills::SkillLibrary;
use serde_json::Value;
use tokio::runtime::Handle;

use crate::headless_executor::HeadlessExecutor;
use crate::stderr_ui::StderrUi;

pub const TICK_SLEEP: Duration = Duration::from_millis(50);
pub const MAX_TICKS: u32 = 1_000_000;
const DONE_PREFIX: &str = "ok: done ";
const TOOL_ROLE: &str = "tool";
const ASSISTANT_ROLE: &str = "assistant";
const CONTENT_KEY: &str = "content";
const ROLE_KEY: &str = "role";
const SYSTEM_PROMPT_MARKER: &str = "SYS";
const NO_ANSWER: &str = "run ended without a final answer";
const NEEDS_INPUT: &str = "the agent needs input: ";
const TICK_LIMIT_REACHED: &str = "run exceeded the tick limit";
const DENIED_NOTICE: &str = "denied (pass --yes to allow)";

fn content_of(message: &Value) -> Option<&str> {
    message[CONTENT_KEY].as_str()
}

fn role_of(message: &Value) -> &str {
    message[ROLE_KEY].as_str().unwrap_or_default()
}

pub fn final_answer(messages: &[Value]) -> Option<String> {
    let summary = messages
        .iter()
        .rev()
        .filter(|message| role_of(message) == TOOL_ROLE)
        .filter_map(content_of)
        .find_map(|text| text.strip_prefix(DONE_PREFIX));
    if let Some(summary) = summary {
        return Some(summary.to_string());
    }
    messages
        .iter()
        .rev()
        .filter(|message| role_of(message) == ASSISTANT_ROLE)
        .filter_map(content_of)
        .find(|text| !text.trim().is_empty())
        .map(str::to_string)
}

fn notice_denied<E, L, U>(runtime: &mut AgentRuntime<E, L, U>, now: Instant)
where
    E: agentic_core::agent::ActionExecutor,
    L: LlmPort,
    U: agentic_core::agent::AgentUi,
{
    if let Some(pending) = runtime.state.pending_approval.as_ref() {
        eprintln!("{}: {DENIED_NOTICE}", pending.detail());
    }
    runtime.deny_pending(now);
}

fn skill_library(paths: &AppPaths) -> SkillLibrary {
    let library = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    library.ensure_default_skills();
    library
}

pub fn run_task<L: LlmPort>(
    llm: L,
    paths: &AppPaths,
    settings: &AgentSettings,
    yes: bool,
    task: &str,
) -> Result<String, String> {
    let (sender, receiver) = mpsc::channel();
    let code_runner = CodeRunner::new(
        std::sync::Arc::new(agentic_linux::code::LinuxCodeSandbox::new(
            &settings.python_mode,
        )),
        sender,
    );
    let executor = HeadlessExecutor::new(Handle::try_current().ok());
    let mut runtime = AgentRuntime::new(executor, llm, StderrUi, receiver)
        .with_approvals(Approvals::from_paths(paths, yes))
        .with_context_compress(settings.agent_context_compress)
        .with_base_prompt(base_prompt())
        .with_run_store(RunStore::at(paths.runs_dir()))
        .with_memory(MemoryStore::at(paths.memory_dir()))
        .with_skills(skill_library(paths))
        .with_files(FileTools::new(paths, &home_dir()))
        .with_code_runner(code_runner)
        .with_continuation(Continuation {
            auto_continue: settings.agent_auto_continue,
            max_cycles: settings.agent_max_cycles,
        });
    runtime.state.max_steps = settings.agent_max_steps;
    runtime.start(SYSTEM_PROMPT_MARKER, task, Instant::now());
    for _ in 0..MAX_TICKS {
        let now = Instant::now();
        runtime.tick(now);
        if runtime.state.pending_approval.is_some() {
            if yes {
                runtime.allow_pending(false, now);
            } else {
                notice_denied(&mut runtime, now);
            }
        }
        if !runtime.state.running {
            return conclude(&runtime);
        }
        std::thread::sleep(TICK_SLEEP);
    }
    Err(TICK_LIMIT_REACHED.to_string())
}

fn conclude<E, L, U>(runtime: &AgentRuntime<E, L, U>) -> Result<String, String>
where
    E: agentic_core::agent::ActionExecutor,
    L: LlmPort,
    U: agentic_core::agent::AgentUi,
{
    if let Some(question) = runtime.state.question.as_ref() {
        return Err(format!("{NEEDS_INPUT}{}", question.text));
    }
    final_answer(&runtime.thread_messages()).ok_or_else(|| NO_ANSWER.to_string())
}
