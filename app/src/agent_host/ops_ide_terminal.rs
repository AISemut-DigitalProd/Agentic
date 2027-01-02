use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};
use tauri::AppHandle;

use super::ops_ide::checked_workspace;
use crate::agent_host::panel_ui::emit;

const DEFAULT_PATH: &str =
    "/opt/homebrew/bin:/opt/homebrew/sbin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin";
const READ_BUF_BYTES: usize = 2048;

#[derive(Default)]
struct TermSession {
    cwd: Option<PathBuf>,
    prev_cwd: Option<PathBuf>,
    running_pid: Option<u32>,
    generation: u64,
}

fn sessions() -> &'static Mutex<HashMap<String, TermSession>> {
    static MAP: OnceLock<Mutex<HashMap<String, TermSession>>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn current_cwd(workspace: &Path) -> PathBuf {
    let key = workspace.to_string_lossy().into_owned();
    let mut map = sessions().lock().unwrap_or_else(|e| e.into_inner());
    let s = map.entry(key).or_default();
    let dir = s.cwd.clone().unwrap_or_else(|| workspace.to_path_buf());
    if dir.is_dir() {
        dir
    } else {
        s.cwd = Some(workspace.to_path_buf());
        workspace.to_path_buf()
    }
}

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "ideTermExec" | "ideTerminal" => exec(app, payload),
        "ideTermKill" => kill(app, payload),
        "ideTermReset" => reset(app, payload),
        _ => return false,
    }
    true
}

fn build_path_env(home: &str) -> String {
    let mut parts = vec![
        format!("{home}/.cargo/bin"),
        format!("{home}/.local/bin"),
        format!("{home}/.bun/bin"),
    ];
    if let Ok(cur) = std::env::var("PATH")
        && !cur.is_empty()
    {
        parts.push(cur);
    }
    parts.push(DEFAULT_PATH.to_string());
    parts.join(":")
}

fn try_builtin_cd(workspace: &Path, cwd: &Path, prev: Option<&Path>, cmd: &str) -> Option<Result<PathBuf, String>> {
    let trimmed = cmd.trim();
    if trimmed != "cd" && !trimmed.starts_with("cd ") && !trimmed.starts_with("cd\t") {
        return None;
    }
    // Let compound shell commands (e.g. `cd foo && npm test`) execute normally in the shell
    if trimmed.contains("&&") || trimmed.contains("||") || trimmed.contains(';') || trimmed.contains('|') {
        return None;
    }
    let raw_arg = trimmed.strip_prefix("cd").unwrap_or_default().trim();
    let unquoted = raw_arg
        .trim_matches('"')
        .trim_matches('\'')
        .trim();
    let target = if unquoted.is_empty() || unquoted == "~" {
        workspace.to_path_buf()
    } else if unquoted == "-" {
        prev.map(Path::to_path_buf).unwrap_or_else(|| workspace.to_path_buf())
    } else if let Some(rest) = unquoted.strip_prefix("~/") {
        let home = std::env::var("HOME").unwrap_or_else(|_| workspace.to_string_lossy().into_owned());
        PathBuf::from(home).join(rest)
    } else {
        let p = PathBuf::from(unquoted);
        if p.is_absolute() { p } else { cwd.join(p) }
    };
    match target.canonicalize() {
        Ok(canon) if canon.is_dir() => Some(Ok(canon)),
        Ok(_) => Some(Err(format!("cd: not a directory: {unquoted}"))),
        Err(_) => Some(Err(format!("cd: no such file or directory: {unquoted}"))),
    }
}

fn exec(app: &AppHandle, payload: &Value) {
    let cmd = payload["command"].as_str().unwrap_or_default().trim().to_string();
    if cmd.is_empty() {
        return;
    }
    let Some(ws) = checked_workspace(app, payload) else { return };
    let ws_key = ws.to_string_lossy().into_owned();

    if cmd == "clear" {
        let cwd = current_cwd(&ws);
        emit(app, "ideTermState", json!({
            "workspace": ws_key, "cwd": cwd, "running": false, "cleared": true, "exitCode": 0
        }));
        return;
    }

    let (cwd, prev_cwd, generation) = {
        let mut map = sessions().lock().unwrap_or_else(|e| e.into_inner());
        let s = map.entry(ws_key.clone()).or_default();
        if let Some(old_pid) = s.running_pid.take() {
            send_kill_group(old_pid);
        }
        s.generation += 1;
        let cur = s.cwd.clone().filter(|p| p.is_dir()).unwrap_or_else(|| ws.clone());
        s.cwd = Some(cur.clone());
        (cur, s.prev_cwd.clone(), s.generation)
    };

    if let Some(cd_res) = try_builtin_cd(&ws, &cwd, prev_cwd.as_deref(), &cmd) {
        match cd_res {
            Ok(next) => {
                let mut map = sessions().lock().unwrap_or_else(|e| e.into_inner());
                let s = map.entry(ws_key.clone()).or_default();
                s.prev_cwd = Some(cwd.clone());
                s.cwd = Some(next.clone());
                emit(app, "ideTermState", json!({
                    "workspace": ws_key, "cwd": next, "running": false, "exitCode": 0, "command": cmd
                }));
            }
            Err(err) => {
                emit(app, "ideTermChunk", json!({
                    "workspace": ws_key, "stream": "stderr", "text": format!("{err}\n")
                }));
                emit(app, "ideTermState", json!({
                    "workspace": ws_key, "cwd": cwd, "running": false, "exitCode": 1, "command": cmd
                }));
            }
        }
        return;
    }

    emit(app, "ideTermState", json!({
        "workspace": ws_key, "cwd": cwd, "running": true, "command": cmd
    }));

    let app_run = app.clone();
    let ws_key_run = ws_key.clone();
    let cwd_run = cwd.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let home = std::env::var("HOME").unwrap_or_else(|_| ws.to_string_lossy().into_owned());
        let shell = if Path::new("/bin/zsh").is_file() { "/bin/zsh" } else { "/bin/sh" };
        let mut command = Command::new(shell);
        command
            .args(["-c", &cmd])
            .current_dir(&cwd_run)
            .env("HOME", &home)
            .env("PATH", build_path_env(&home))
            .env("TERM", "xterm-256color")
            .env("COLORTERM", "truecolor")
            .env("LANG", "en_US.UTF-8")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }

        let mut child = match command.spawn() {
            Ok(c) => c,
            Err(err) => {
                emit(&app_run, "ideTermChunk", json!({
                    "workspace": ws_key_run, "stream": "stderr", "text": format!("Failed to start shell: {err}\n")
                }));
                emit(&app_run, "ideTermState", json!({
                    "workspace": ws_key_run, "cwd": cwd_run, "running": false, "exitCode": 127, "command": cmd
                }));
                return;
            }
        };

        let pid = child.id();
        {
            let mut map = sessions().lock().unwrap_or_else(|e| e.into_inner());
            if let Some(s) = map.get_mut(&ws_key_run)
                && s.generation == generation
            {
                s.running_pid = Some(pid);
            }
        }

        let stdout_handle = child.stdout.take().map(|out| {
            let app_c = app_run.clone();
            let ws_c = ws_key_run.clone();
            std::thread::spawn(move || stream_pipe(out, app_c, ws_c, "stdout", generation))
        });
        let stderr_handle = child.stderr.take().map(|err| {
            let app_c = app_run.clone();
            let ws_c = ws_key_run.clone();
            std::thread::spawn(move || stream_pipe(err, app_c, ws_c, "stderr", generation))
        });

        let status = child.wait().ok();
        if let Some(h) = stdout_handle { let _ = h.join(); }
        if let Some(h) = stderr_handle { let _ = h.join(); }

        let exit_code = status.and_then(|s| s.code()).unwrap_or(-1);
        let mut stale = false;
        {
            let mut map = sessions().lock().unwrap_or_else(|e| e.into_inner());
            if let Some(s) = map.get_mut(&ws_key_run) {
                if s.generation == generation {
                    s.running_pid = None;
                } else {
                    stale = true;
                }
            }
        }
        if !stale {
            emit(&app_run, "ideTermState", json!({
                "workspace": ws_key_run,
                "cwd": cwd_run,
                "running": false,
                "exitCode": exit_code,
                "command": cmd,
            }));
        }
    });
}

fn stream_pipe<R: Read>(mut reader: R, app: AppHandle, ws_key: String, stream: &str, generation: u64) {
    let mut buf = [0u8; READ_BUF_BYTES];
    loop {
        match reader.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                let alive = sessions()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .get(&ws_key)
                    .is_some_and(|s| s.generation == generation);
                if !alive {
                    break;
                }
                let text = String::from_utf8_lossy(&buf[..n]).into_owned();
                emit(&app, "ideTermChunk", json!({
                    "workspace": ws_key, "stream": stream, "text": text
                }));
            }
        }
    }
}

fn kill(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    let ws_key = ws.to_string_lossy().into_owned();
    let (pid, cwd) = {
        let mut map = sessions().lock().unwrap_or_else(|e| e.into_inner());
        let s = map.entry(ws_key.clone()).or_default();
        s.generation += 1;
        let cur = s.cwd.clone().unwrap_or_else(|| ws.clone());
        (s.running_pid.take(), cur)
    };
    if let Some(pid) = pid {
        send_kill_group(pid);
        emit(app, "ideTermChunk", json!({
            "workspace": ws_key, "stream": "stderr", "text": "^C\n"
        }));
    }
    emit(app, "ideTermState", json!({
        "workspace": ws_key, "cwd": cwd, "running": false, "killed": true, "exitCode": 130
    }));
}

fn reset(app: &AppHandle, payload: &Value) {
    let Some(ws) = checked_workspace(app, payload) else { return };
    let ws_key = ws.to_string_lossy().into_owned();
    let pid = {
        let mut map = sessions().lock().unwrap_or_else(|e| e.into_inner());
        let s = map.entry(ws_key.clone()).or_default();
        s.generation += 1;
        s.cwd = Some(ws.clone());
        s.prev_cwd = None;
        s.running_pid.take()
    };
    if let Some(pid) = pid {
        send_kill_group(pid);
    }
    emit(app, "ideTermState", json!({
        "workspace": ws_key, "cwd": ws, "running": false, "cleared": true, "exitCode": 0
    }));
}

pub fn kill_all_sessions() {
    let pids: Vec<u32> = {
        let mut map = sessions().lock().unwrap_or_else(|e| e.into_inner());
        let mut out = Vec::new();
        for s in map.values_mut() {
            s.generation += 1;
            if let Some(pid) = s.running_pid.take() {
                out.push(pid);
            }
        }
        out
    };
    for pid in pids {
        send_kill_group(pid);
    }
}

#[cfg(unix)]
fn send_kill_group(pid: u32) {
    unsafe {
        let pgid = -(pid as libc::pid_t);
        libc::kill(pgid, libc::SIGTERM);
    }
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        unsafe {
            let pgid = -(pid as libc::pid_t);
            libc::kill(pgid, libc::SIGKILL);
        }
    });
}

#[cfg(not(unix))]
fn send_kill_group(_pid: u32) {}
