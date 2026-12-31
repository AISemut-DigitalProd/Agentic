use std::time::{Duration, Instant};

use agentic_core::agent::{AgentRuntime, LlmPort};
use agentic_core::checkpoint::RunStore;
use agentic_core::llm::ModelSpec;
use agentic_core::prompt::{headless_prompt_for_model, primary_model_id};
use agentic_core::settings::{AgentSettings, AppPaths};
use serde_json::Value;

use crate::resume_target::{NO_RUN_TO_RESUME, ResumeTarget};
use crate::run_options::RunOptions;
use crate::run_probe::RunProbe;
use crate::runtime_setup::{HeadlessRuntime, build_runtime};
use crate::stream_events::EventStream;

pub const TICK_SLEEP: Duration = Duration::from_millis(50);
pub const MAX_TICKS: u32 = 1_000_000;
const DONE_PREFIX: &str = "ok: done ";
const TOOL_ROLE: &str = "tool";
const ASSISTANT_ROLE: &str = "assistant";
const CONTENT_KEY: &str = "content";
const ROLE_KEY: &str = "role";
const SYSTEM_PROMPT_MARKER: &str = "SYS";
const NO_ANSWER: &str = "run ended without a final answer";
pub const NEEDS_INPUT: &str = "the agent needs input: ";
pub const MODEL_UNAVAILABLE: &str = "the model was unavailable: ";
pub const RUN_PAUSED: &str = "the run paused: ";
pub const RUN_CANCELLED: &str = "run cancelled";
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

pub(crate) fn headless_prompt(models: &[ModelSpec]) -> String {
    headless_prompt_for_model(primary_model_id(models))
}

pub fn run_task<L: LlmPort>(
    llm: L,
    paths: &AppPaths,
    settings: &AgentSettings,
    yes: bool,
    task: &str,
) -> Result<String, String> {
    run_task_probed(
        llm,
        paths,
        settings,
        RunOptions::new(yes),
        task,
        &RunProbe::default(),
    )
}

pub fn run_task_probed<L: LlmPort>(
    llm: L,
    paths: &AppPaths,
    settings: &AgentSettings,
    options: RunOptions,
    task: &str,
    probe: &RunProbe,
) -> Result<String, String> {
    let RunOptions {
        yes,
        plan,
        stream,
        resume,
        smart,
    } = options;
    let mut runtime = build_runtime(llm, paths, settings, yes, smart);
    runtime.set_plan_mode(plan);
    begin_run(&mut runtime, paths, resume.as_ref(), task)?;
    let mut events =
        stream.then(|| EventStream::new(std::io::stdout(), runtime.state.messages.len()));
    for _ in 0..MAX_TICKS {
        let now = Instant::now();
        runtime.tick(now);
        probe.record(
            runtime.state.run_model_retries,
            runtime.state.run_model_wait,
        );
        if let Some(events) = events.as_mut() {
            events.emit_new(&runtime.state.messages, runtime.state.step);
        }
        if probe.is_cancelled() {
            return Err(RUN_CANCELLED.to_string());
        }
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

fn begin_run<L: LlmPort>(
    runtime: &mut HeadlessRuntime<L>,
    paths: &AppPaths,
    resume: Option<&ResumeTarget>,
    task: &str,
) -> Result<(), String> {
    let now = Instant::now();
    let Some(target) = resume else {
        runtime.start(SYSTEM_PROMPT_MARKER, task, now);
        return Ok(());
    };
    let store = RunStore::at(paths.runs_dir());
    let resumed = target.resolve(&store).is_some_and(|path| match target {
        ResumeTarget::Fork(_) => runtime.fork_run_with_task(&path, task, now),
        _ => runtime.resume_run_with_task(&path, task, now),
    });
    match resumed {
        true => Ok(()),
        false => Err(format!("{NO_RUN_TO_RESUME}{}", target.label())),
    }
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
    if let Some(failure) = runtime.state.model_failure.as_ref() {
        return Err(format!("{MODEL_UNAVAILABLE}{failure}"));
    }
    if let Some(answer) = runtime.state.final_answer.clone() {
        return Ok(answer);
    }
    final_answer(&runtime.thread_messages()).ok_or_else(|| no_answer_reason(&runtime.state))
}

fn no_answer_reason(state: &agentic_core::agent::AgentState) -> String {
    if state.paused && !state.status_text.is_empty() {
        return format!("{RUN_PAUSED}{}", state.status_text);
    }
    NO_ANSWER.to_string()
}
