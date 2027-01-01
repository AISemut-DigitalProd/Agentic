use std::collections::HashMap;
use std::io::Read;
use std::process::{Child, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Instant;

use agentic_core::agent::{ActionOutcome, Observation};
use agentic_core::settings::load_settings;
use agentic_linux::sandbox::{
    Availability, BWRAP, SandboxMode, SandboxSpec, bwrap_args, configured_mode, limited_command,
    limiter, resolve_mode, run_sandboxed, seatbelt_command,
};
use serde_json::{Value, json};
use tauri::Manager;

use super::completion::send_when_ready;
use crate::agent_host::PageExecutor;
use crate::state::AppState;

const DEFAULT_TIMEOUT_SECS: u64 = 30;
const MAX_PROCS: usize = 6;
const LOG_CAP_BYTES: usize = 16_000;

struct ManagedProc {
    command: String,
    child: Child,
    logs: Arc<Mutex<String>>,
}

fn registry() -> &'static Mutex<HashMap<String, ManagedProc>> {
    static PROCS: OnceLock<Mutex<HashMap<String, ManagedProc>>> = OnceLock::new();
    PROCS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn run_terminal(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let command = action["command"].as_str().unwrap_or_default().trim().to_string();
    if command.is_empty() {
        return ActionOutcome::Continue {
            observation: "terminal: command is required.".to_string(),
        };
    }
    let timeout = action["timeout_secs"].as_u64().unwrap_or(DEFAULT_TIMEOUT_SECS);
    let paths = executor.app.state::<AppState>().paths.clone();
    let settings = load_settings(&paths);
    let requested = configured_mode(&settings.python_mode);
    let work_dir = super::super::ops_extras::ops_ide::resolve_workspace(&paths);
    let _ = std::fs::create_dir_all(&work_dir);
    executor.log(&format!("$ {command}"));
    send_when_ready(executor.completions.clone(), async move {
        let result = tokio::task::spawn_blocking(move || {
            let mode = resolve_mode(&requested, Availability::probe())?;
            let spec = SandboxSpec::new(vec!["/bin/sh".into(), "-c".into(), command], work_dir, timeout);
            let out = run_sandboxed(mode, &spec);
            Ok::<_, String>(json!({
                "status": if out.success() { "success" } else { "error" },
                "exit_code": out.exit_code,
                "timed_out": out.timed_out,
                "stdout": out.stdout,
                "stderr": out.stderr,
            }))
        })
        .await
        .unwrap_or_else(|e| Err(e.to_string()));
        let text = match result {
            Ok(val) => format!("terminal result: {val}"),
            Err(err) => format!("terminal error: {err}"),
        };
        Observation::new(text, Instant::now())
    });
    ActionOutcome::Async
}

pub fn manage_process(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let op = action["op"].as_str().unwrap_or("list").trim();
    let observation = match op {
        "list" => list_procs(),
        "logs" => read_logs(action["id"].as_str().unwrap_or_default()),
        "stop" => stop_proc(action["id"].as_str().unwrap_or_default()),
        "start" => start_proc(executor, action),
        other => format!("process_manage: unknown op '{other}'. Use start, list, logs, or stop."),
    };
    executor.log(&format!("process_manage({op})"));
    ActionOutcome::Continue { observation }
}

fn start_proc(executor: &PageExecutor, action: &Value) -> String {
    let cmd_str = action["command"].as_str().unwrap_or_default().trim().to_string();
    if cmd_str.is_empty() {
        return "process_manage: command is required to start.".to_string();
    }
    let paths = executor.app.state::<AppState>().paths.clone();
    let work_dir = super::super::ops_extras::ops_ide::resolve_workspace(&paths);
    let _ = std::fs::create_dir_all(&work_dir);
    let avail = Availability::probe();
    let mode = match resolve_mode("auto", avail) {
        Ok(m) if m != SandboxMode::Docker => m,
        _ => return "process_manage: local Seatbelt or bubblewrap sandbox required.".to_string(),
    };
    let mut map = registry().lock().unwrap_or_else(|e| e.into_inner());
    if map.len() >= MAX_PROCS {
        return format!("process_manage: limit of {MAX_PROCS} background processes reached.");
    }
    let id = action["id"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("proc-{}", map.len() + 1));
    let spec = SandboxSpec::new(vec!["/bin/sh".into(), "-c".into(), cmd_str.clone()], work_dir, 120);
    let mut command = if mode == SandboxMode::Seatbelt {
        seatbelt_command(&spec)
    } else {
        limited_command(limiter(), BWRAP, &bwrap_args(&spec))
    };
    let Ok(mut child) = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() else {
        return "process_manage: failed to spawn sandboxed process.".to_string();
    };
    let logs = Arc::new(Mutex::new(String::new()));
    if let Some(stdout) = child.stdout.take() {
        pump_logs(stdout, Arc::clone(&logs));
    }
    if let Some(stderr) = child.stderr.take() {
        pump_logs(stderr, Arc::clone(&logs));
    }
    map.insert(id.clone(), ManagedProc { command: cmd_str, child, logs });
    format!("process_manage: started '{id}'")
}

fn pump_logs<R: Read + Send + 'static>(mut reader: R, logs: Arc<Mutex<String>>) {
    thread::spawn(move || {
        let mut buf = [0u8; 2048];
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 {
                break;
            }
            let chunk = String::from_utf8_lossy(&buf[..n]);
            let mut guard = logs.lock().unwrap_or_else(|e| e.into_inner());
            guard.push_str(&chunk);
            if guard.len() > LOG_CAP_BYTES {
                let trim = guard.len() - LOG_CAP_BYTES;
                let cut = guard.ceil_char_boundary(trim);
                guard.drain(..cut);
            }
        }
    });
}

fn list_procs() -> String {
    let mut map = registry().lock().unwrap_or_else(|e| e.into_inner());
    if map.is_empty() {
        return "process_manage: no background processes.".to_string();
    }
    let lines: Vec<String> = map
        .iter_mut()
        .map(|(id, p)| {
            let status = match p.child.try_wait() {
                Ok(Some(code)) => format!("exited({code})"),
                _ => "running".to_string(),
            };
            format!("- {id} [{status}]: {}", p.command)
        })
        .collect();
    lines.join("\n")
}

fn read_logs(id: &str) -> String {
    let map = registry().lock().unwrap_or_else(|e| e.into_inner());
    let Some(proc) = map.get(id.trim()) else {
        return format!("process_manage: process '{id}' not found.");
    };
    let text = proc.logs.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if text.is_empty() { "(no output yet)".to_string() } else { text }
}

fn stop_proc(id: &str) -> String {
    let mut map = registry().lock().unwrap_or_else(|e| e.into_inner());
    let Some(mut proc) = map.remove(id.trim()) else {
        return format!("process_manage: process '{id}' not found.");
    };
    let _ = proc.child.kill();
    let _ = proc.child.wait();
    format!("process_manage: stopped '{id}'")
}
