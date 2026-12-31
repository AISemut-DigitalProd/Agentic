use crate::eval::request::{EvalRequest, parse_eval};
use crate::export_trajectory::{ExportRequest, parse_export};
use crate::resume_target::ResumeTarget;
use crate::run_args::{RUN_HELP, parse_run};
use crate::skills_command::{SkillsAction, parse_skills};

pub const DEFAULT_PORT: u16 = 8787;
pub const LOOPBACK: &str = "127.0.0.1";
pub const TOKEN_ENV: &str = "AGENTIC_API_TOKEN";
pub const USAGE: &str = "usage: agentic run [--yes] [--json | --stream] [--plan] [--max-steps N] [--resume <run-id> | --continue | --fork <run-id>] <task> | agentic runs | agentic compact <run-id> | agentic serve [--port N] [--host ADDR] [--token-file PATH] [--yes] | agentic mcp [--yes] | agentic export-trajectory (--session <id> | --all) --out <path> [--force] | agentic skills (list | pin <name> | unpin <name>) | agentic commands | agentic trust [path] | agentic doctor | agentic eval [--tasks <path>] [--filter <text>] [--timeout-secs <n>] [--model <label>] [--out-dir <dir>]";

pub const VERSION_TEXT: &str = concat!("agentic ", env!("CARGO_PKG_VERSION"));
const VERSION_NAMES: [&str; 3] = ["--version", "-V", "version"];
const HELP_NAMES: [&str; 3] = ["--help", "-h", "help"];
const PORT_FLAG: &str = "--port";
const HOST_FLAG: &str = "--host";
const TOKEN_FILE_FLAG: &str = "--token-file";
pub(crate) const YES_FLAG: &str = "--yes";

#[derive(Debug, PartialEq)]
pub enum Command {
    Run {
        task: String,
        yes: bool,
        json: bool,
        stream: bool,
        plan: bool,
        max_steps: Option<u32>,
        resume: Option<ResumeTarget>,
    },
    Runs,
    Compact {
        run_id: String,
    },
    RunHelp,
    Serve {
        host: String,
        port: u16,
        token_file: Option<String>,
        yes: bool,
    },
    Mcp {
        yes: bool,
    },
    ExportTrajectory(ExportRequest),
    Doctor,
    Skills(SkillsAction),
    Commands,
    Trust {
        path: Option<String>,
    },
    Eval(EvalRequest),
    Version,
    Help,
}

impl Command {
    pub fn yes(&self) -> bool {
        match self {
            Command::Run { yes, .. } | Command::Serve { yes, .. } | Command::Mcp { yes } => *yes,
            Command::ExportTrajectory(_)
            | Command::Runs
            | Command::Compact { .. }
            | Command::Doctor
            | Command::Skills(_)
            | Command::Commands
            | Command::Trust { .. }
            | Command::Eval(_)
            | Command::Version
            | Command::Help
            | Command::RunHelp => false,
        }
    }

    pub fn info_text(&self) -> Option<&'static str> {
        match self {
            Command::Version => Some(VERSION_TEXT),
            Command::Help => Some(USAGE),
            Command::RunHelp => Some(RUN_HELP),
            _ => None,
        }
    }
}

pub fn parse(args: &[String]) -> Result<Command, String> {
    let (name, rest) = args.split_first().ok_or(USAGE)?;
    match name.as_str() {
        "run" => parse_run(rest),
        "serve" => parse_serve(rest),
        "mcp" => parse_mcp(rest),
        "export-trajectory" => parse_export(rest).map(Command::ExportTrajectory),
        "runs" if rest.is_empty() => Ok(Command::Runs),
        "compact" => parse_compact(rest),
        "eval" => parse_eval(rest).map(Command::Eval),
        "doctor" if rest.is_empty() => Ok(Command::Doctor),
        "skills" => parse_skills(rest),
        "commands" if rest.is_empty() => Ok(Command::Commands),
        "trust" => parse_trust(rest),
        name if rest.is_empty() && VERSION_NAMES.contains(&name) => Ok(Command::Version),
        name if rest.is_empty() && HELP_NAMES.contains(&name) => Ok(Command::Help),
        _ => Err(USAGE.to_string()),
    }
}

fn parse_compact(rest: &[String]) -> Result<Command, String> {
    match rest {
        [run_id] => Ok(Command::Compact {
            run_id: run_id.clone(),
        }),
        _ => Err(USAGE.to_string()),
    }
}

fn parse_trust(rest: &[String]) -> Result<Command, String> {
    match rest {
        [] => Ok(Command::Trust { path: None }),
        [path] => Ok(Command::Trust {
            path: Some(path.clone()),
        }),
        _ => Err(USAGE.to_string()),
    }
}

fn parse_mcp(rest: &[String]) -> Result<Command, String> {
    match rest {
        [] => Ok(Command::Mcp { yes: false }),
        [flag] if flag == YES_FLAG => Ok(Command::Mcp { yes: true }),
        _ => Err(USAGE.to_string()),
    }
}

fn parse_serve(rest: &[String]) -> Result<Command, String> {
    let mut host = LOOPBACK.to_string();
    let mut port = DEFAULT_PORT;
    let mut token_file = None;
    let mut yes = false;
    let mut iter = rest.iter();
    while let Some(flag) = iter.next() {
        if flag == YES_FLAG {
            yes = true;
            continue;
        }
        let value = iter.next().ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            PORT_FLAG => port = value.parse().map_err(|_| format!("bad port: {value}"))?,
            HOST_FLAG => host = value.clone(),
            TOKEN_FILE_FLAG => token_file = Some(value.clone()),
            _ => return Err(USAGE.to_string()),
        }
    }
    Ok(Command::Serve {
        host,
        port,
        token_file,
        yes,
    })
}
