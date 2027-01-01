pub const EXIT_OK: u8 = 0;
pub const EXIT_RUNTIME: u8 = 1;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_VERIFY_FAILED: u8 = 3;
pub const EXIT_BUDGET: u8 = 4;

pub const EXEC_USAGE: &str = "usage: mochi exec [--cwd DIR] [--worktree] [--branch BASE] [--verify CMD] [--max-cycles N] [--timeout-mins M] [--model LABEL] [--json|--jsonl-events] [-o|--output-last-message PATH] [--pr-draft] [--delegate codex] [--yes] <task>";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecRequest {
    pub task: String,
    pub cwd: Option<String>,
    pub worktree: bool,
    pub base_branch: Option<String>,
    pub verify_cmd: Option<String>,
    pub max_cycles: u32,
    pub timeout_mins: u64,
    pub model: Option<String>,
    pub json_events: bool,
    pub output_last_message: Option<String>,
    pub pr_draft: bool,
    pub delegate_codex: bool,
    pub yes: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecOutcome {
    pub exit_code: u8,
    pub status: String,
    pub summary: String,
    pub pr_url: String,
}

pub fn parse_exec(rest: &[String]) -> Result<ExecRequest, String> {
    let mut req = ExecRequest {
        task: String::new(),
        cwd: None,
        worktree: false,
        base_branch: None,
        verify_cmd: None,
        max_cycles: 15,
        timeout_mins: 60,
        model: None,
        json_events: false,
        output_last_message: None,
        pr_draft: false,
        delegate_codex: false,
        yes: false,
    };
    let mut words = Vec::new();
    let mut iter = rest.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--worktree" => req.worktree = true,
            "--json" | "--jsonl-events" => req.json_events = true,
            "--pr-draft" => req.pr_draft = true,
            "--yes" => req.yes = true,
            "--cwd" | "-C" => req.cwd = Some(next_val(&mut iter, arg)?),
            "--branch" => req.base_branch = Some(next_val(&mut iter, arg)?),
            "--verify" => req.verify_cmd = Some(next_val(&mut iter, arg)?),
            "--model" | "-m" => req.model = Some(next_val(&mut iter, arg)?),
            "-o" | "--output-last-message" => req.output_last_message = Some(next_val(&mut iter, arg)?),
            "--max-cycles" => {
                let raw = next_val(&mut iter, arg)?;
                req.max_cycles = raw.parse::<u32>().map_err(|_| format!("bad --max-cycles: {raw}"))?.clamp(1, 50);
            }
            "--timeout-mins" => {
                let raw = next_val(&mut iter, arg)?;
                req.timeout_mins = raw.parse::<u64>().map_err(|_| format!("bad --timeout-mins: {raw}"))?.clamp(1, 480);
            }
            "--delegate" => {
                let raw = next_val(&mut iter, arg)?;
                if raw.eq_ignore_ascii_case("codex") {
                    req.delegate_codex = true;
                } else {
                    return Err(format!("unsupported --delegate target: {raw} (use 'codex')"));
                }
            }
            flag if flag.starts_with('-') => return Err(format!("unknown exec flag: {flag}\n{EXEC_USAGE}")),
            word => words.push(word.to_string()),
        }
    }
    req.task = words.join(" ").trim().to_string();
    if req.task.is_empty() {
        return Err(EXEC_USAGE.to_string());
    }
    Ok(req)
}

pub fn exit_code_for_status(status: &str) -> u8 {
    match status {
        "needs_review" | "completed" | "merged" => EXIT_OK,
        "paused" | "stagnated" => EXIT_BUDGET,
        "failed" => EXIT_VERIFY_FAILED,
        _ => EXIT_RUNTIME,
    }
}

fn next_val(iter: &mut std::slice::Iter<'_, String>, flag: &str) -> Result<String, String> {
    iter.next().cloned().ok_or_else(|| format!("{flag} needs a value"))
}
