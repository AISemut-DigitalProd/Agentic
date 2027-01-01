use crate::exec_cmd::{ExecRequest, parse_exec};
use crate::export_trajectory::{ExportRequest, parse_export};

pub const DEFAULT_PORT: u16 = 8787;
pub const LOOPBACK: &str = "127.0.0.1";
pub const TOKEN_ENV: &str = "AGENTIC_API_TOKEN";
pub const USAGE: &str = "usage: mochi exec [--worktree] [--verify CMD] [--json] <task> | agentic run [--yes] <task> | agentic serve [--port N] [--host ADDR] [--token-file PATH] [--yes] | agentic mcp [--yes] | agentic export-trajectory (--session <id> | --all) --out <path> [--force] | agentic doctor";

pub const VERSION_TEXT: &str = concat!("agentic ", env!("CARGO_PKG_VERSION"));
const VERSION_NAMES: [&str; 3] = ["--version", "-V", "version"];
const HELP_NAMES: [&str; 3] = ["--help", "-h", "help"];
const PORT_FLAG: &str = "--port";
const HOST_FLAG: &str = "--host";
const TOKEN_FILE_FLAG: &str = "--token-file";
const YES_FLAG: &str = "--yes";

#[derive(Debug, PartialEq)]
pub enum Command {
    Exec(ExecRequest),
    Run {
        task: String,
        yes: bool,
    },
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
    Version,
    Help,
}

impl Command {
    pub fn yes(&self) -> bool {
        match self {
            Command::Exec(req) => req.yes,
            Command::Run { yes, .. } | Command::Serve { yes, .. } | Command::Mcp { yes } => *yes,
            Command::ExportTrajectory(_) | Command::Doctor | Command::Version | Command::Help => {
                false
            }
        }
    }

    pub fn info_text(&self) -> Option<&'static str> {
        match self {
            Command::Version => Some(VERSION_TEXT),
            Command::Help => Some(USAGE),
            _ => None,
        }
    }
}

pub fn parse(args: &[String]) -> Result<Command, String> {
    let (name, rest) = args.split_first().ok_or(USAGE)?;
    match name.as_str() {
        "exec" => parse_exec(rest).map(Command::Exec),
        "run" => parse_run(rest),
        "serve" => parse_serve(rest),
        "mcp" => parse_mcp(rest),
        "export-trajectory" => parse_export(rest).map(Command::ExportTrajectory),
        "doctor" if rest.is_empty() => Ok(Command::Doctor),
        name if rest.is_empty() && VERSION_NAMES.contains(&name) => Ok(Command::Version),
        name if rest.is_empty() && HELP_NAMES.contains(&name) => Ok(Command::Help),
        _ => Err(USAGE.to_string()),
    }
}

fn parse_run(rest: &[String]) -> Result<Command, String> {
    let (flags, words): (Vec<&str>, Vec<&str>) = rest
        .iter()
        .map(String::as_str)
        .partition(|word| *word == YES_FLAG);
    let task = words.join(" ");
    if task.trim().is_empty() {
        return Err(USAGE.to_string());
    }
    Ok(Command::Run {
        task,
        yes: !flags.is_empty(),
    })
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
