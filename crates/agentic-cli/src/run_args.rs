use crate::args::{Command, USAGE, YES_FLAG};
use crate::resume_target::ResumeTarget;

const JSON_FLAG: &str = "--json";
const STREAM_FLAG: &str = "--stream";
const PLAN_FLAG: &str = "--plan";
const MAX_STEPS_FLAG: &str = "--max-steps";
const RESUME_FLAG: &str = "--resume";
const CONTINUE_FLAG: &str = "--continue";
const FORK_FLAG: &str = "--fork";
const HELP_FLAGS: [&str; 2] = ["--help", "-h"];
pub const OUTPUT_CONFLICT: &str = "use either --json or --stream, not both";
pub const RESUME_CONFLICT: &str =
    "use only one of --resume <run-id>, --continue or --fork <run-id>";

pub const RUN_HELP: &str = "usage: agentic run [--yes] [--json | --stream] [--plan] [--max-steps N] [--resume <run-id> | --continue | --fork <run-id>] <task>
       agentic runs

options:
  --yes              allow actions that would otherwise be denied
  --json             print {\"status\", \"answer\", \"exit_code\"} as JSON on stdout; logs stay on stderr
  --stream           print one JSON event per line on stdout (NDJSON): {\"type\": \"step\" | \"tool\" | \"tool_result\" | \"final\", ...}; logs stay on stderr
  --plan             read-only: investigate and answer with a written plan, change nothing
  --max-steps N      override the step limit for this run
  --resume <run-id>  continue a saved run (see `agentic runs`) with <task> as the next instruction
  --continue         continue the most recent saved run with <task> as the next instruction
  --fork <run-id>    start a new run from a copy of a saved run's history with <task>; the saved run stays unchanged

agentic runs lists recent saved runs: id, done or open, steps taken, task.

shell hooks (shell-hooks.json) also fire here: session_start can add context to the prompt, and stop (exit code 2) sends its stderr back to the model and keeps the run going, at most 2 times.

exit codes:
  0    success
  1    failure or no final answer
  2    the agent needs input (it asked a question)
  3    the model is unavailable
  4    the run paused or an approval was denied
  130  cancelled";

#[derive(Default)]
struct RunFlags {
    yes: bool,
    json: bool,
    stream: bool,
    plan: bool,
    max_steps: Option<u32>,
    resume: Option<ResumeTarget>,
}

impl RunFlags {
    fn set_resume(&mut self, target: ResumeTarget) -> Result<(), String> {
        if self.resume.replace(target).is_some() {
            return Err(RESUME_CONFLICT.to_string());
        }
        Ok(())
    }
}

pub fn parse_run(rest: &[String]) -> Result<Command, String> {
    let mut flags = RunFlags::default();
    let mut words = Vec::new();
    let mut iter = rest.iter();
    while let Some(word) = iter.next() {
        match word.as_str() {
            YES_FLAG => flags.yes = true,
            JSON_FLAG => flags.json = true,
            STREAM_FLAG => flags.stream = true,
            PLAN_FLAG => flags.plan = true,
            MAX_STEPS_FLAG => flags.max_steps = Some(parse_steps(iter.next())?),
            RESUME_FLAG => {
                flags.set_resume(parse_run_id(iter.next(), RESUME_FLAG, ResumeTarget::Id)?)?
            }
            CONTINUE_FLAG => flags.set_resume(ResumeTarget::Latest)?,
            FORK_FLAG => {
                flags.set_resume(parse_run_id(iter.next(), FORK_FLAG, ResumeTarget::Fork)?)?
            }
            flag if HELP_FLAGS.contains(&flag) => return Ok(Command::RunHelp),
            _ => words.push(word.as_str()),
        }
    }
    if flags.json && flags.stream {
        return Err(OUTPUT_CONFLICT.to_string());
    }
    let task = words.join(" ");
    if task.trim().is_empty() {
        return Err(USAGE.to_string());
    }
    Ok(Command::Run {
        task,
        yes: flags.yes,
        json: flags.json,
        stream: flags.stream,
        plan: flags.plan,
        max_steps: flags.max_steps,
        resume: flags.resume,
    })
}

fn parse_run_id(
    value: Option<&String>,
    flag: &str,
    target: fn(String) -> ResumeTarget,
) -> Result<ResumeTarget, String> {
    match value.map(|id| id.trim()).filter(|id| !id.is_empty()) {
        Some(id) => Ok(target(id.to_string())),
        None => Err(format!("{flag} needs a run id")),
    }
}

fn parse_steps(value: Option<&String>) -> Result<u32, String> {
    let value = value.ok_or(format!("{MAX_STEPS_FLAG} needs a value"))?;
    match value.parse::<u32>() {
        Ok(steps) if steps > 0 => Ok(steps),
        _ => Err(format!("bad {MAX_STEPS_FLAG}: {value}")),
    }
}
