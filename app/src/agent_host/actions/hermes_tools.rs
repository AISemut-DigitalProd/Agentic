use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use agentic_core::agent::{ActionOutcome, Observation};
use agentic_core::gateway::channels::{dispatch_channel_message, load_hub_config};
use agentic_core::memory::StateDb;
use agentic_core::profiles::multi_bot::{MultiBotStore, default_multi_bot_dir};
use serde_json::{Value, json};
use tauri::Manager;

use super::completion::send_when_ready;
use super::{apps, desktop, desktop_marks, terminal};
use crate::agent_host::PageExecutor;
use crate::state::AppState;

pub fn run_applescript(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let script = action["script"].as_str().unwrap_or_default().trim().to_string();
    if script.is_empty() {
        return ActionOutcome::Continue { observation: "applescript: script is required.".into() };
    }
    let is_jxa = action["language"].as_str().is_some_and(|l| l.eq_ignore_ascii_case("javascript"));
    let timeout = action["timeout_secs"].as_u64().unwrap_or(20).clamp(2, 120);
    executor.log(&format!("osascript({})", if is_jxa { "JXA" } else { "AppleScript" }));
    send_when_ready(executor.completions.clone(), async move {
        let out = tokio::task::spawn_blocking(move || exec_osascript(&script, is_jxa, timeout))
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
        let text = match out {
            Ok(s) => format!("applescript ok:\n{s}"),
            Err(e) => format!("applescript error: {e}"),
        };
        Observation::new(text, Instant::now())
    });
    ActionOutcome::Async
}

pub fn exec_osascript(script: &str, is_jxa: bool, timeout_secs: u64) -> Result<String, String> {
    let mut cmd = Command::new("/usr/bin/osascript");
    if is_jxa {
        cmd.args(["-l", "JavaScript"]);
    }
    cmd.args(["-e", script]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("osascript spawn failed: {e}"))?;
    let started = Instant::now();
    let limit = Duration::from_secs(timeout_secs);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() >= limit => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Timed out after {timeout_secs}s."));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => return Err(e.to_string()),
        }
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        Ok(if stdout.is_empty() { "(ok)".into() } else { stdout })
    } else {
        Err(if stderr.is_empty() { stdout } else { stderr })
    }
}

pub fn computer_use(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let sub = action["action"].as_str().unwrap_or("snapshot").trim();
    match sub {
        "snapshot" => desktop_marks::desktop_snapshot(executor),
        "click" => desktop::desktop_click(executor, &json!({ "x": action["x"], "y": action["y"], "button": "left" })),
        "double_click" => desktop::desktop_click(executor, &json!({ "x": action["x"], "y": action["y"], "button": "left", "clicks": 2 })),
        "type" => desktop::desktop_type(executor, &json!({ "text": action["text"] })),
        "key" => desktop::desktop_key(executor, &json!({ "key": action["key"] })),
        "scroll" => desktop::desktop_scroll(executor, &json!({ "x": action["x"], "y": action["y"], "delta_y": action["delta_y"] })),
        "focus_app" => apps::desktop_focus(executor, &json!({ "app": action["app"] })),
        "applescript" => run_applescript(executor, &json!({ "script": action["script"] })),
        "shell" => terminal::run_terminal(executor, &json!({ "command": action["command"] })),
        other => ActionOutcome::Continue { observation: format!("computer_use: unknown action '{other}'.") },
    }
}

pub fn memory_fts_search(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let query = action["query"].as_str().unwrap_or_default();
    let limit = action["limit"].as_u64().unwrap_or(15) as usize;
    let db_path = default_multi_bot_dir(&executor.app.state::<AppState>().paths.data_dir).join("state.db");
    let obs = match StateDb::open(&db_path).and_then(|db| db.search(query, None, limit)) {
        Ok(hits) if hits.is_empty() => format!("memory_fts_search: no matches for '{query}'."),
        Ok(hits) => hits
            .iter()
            .map(|h| format!("[#{} | {} | {}] {}: {}", h.id, h.kind, h.profile, h.title, h.content))
            .collect::<Vec<_>>()
            .join("\n"),
        Err(err) => format!("memory_fts_search error: {err}"),
    };
    ActionOutcome::Continue { observation: obs }
}

pub fn bot_message_tool(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let from = action["from"].as_str().unwrap_or("mochi-main").to_string();
    let to = action["to"].as_str().unwrap_or_default().to_string();
    let ch_id = action["channel"].as_str().unwrap_or_default().to_string();
    let msg = action["message"].as_str().unwrap_or_default().to_string();
    let root = default_multi_bot_dir(&executor.app.state::<AppState>().paths.data_dir);
    let _ = MultiBotStore::new(root.clone()).post_bus(&from, &to, &ch_id, &msg);
    let _ = StateDb::open(&root.join("state.db")).and_then(|db| db.insert("message", &from, &format!("to:{to}"), &msg, &ch_id));
    if ch_id.trim().is_empty() {
        return ActionOutcome::Continue { observation: format!("Posted inter-bot message from @{from} to @{to}.") };
    }
    let cfg = load_hub_config(&root.join("channels.json"));
    let Some(raw_channel) = cfg.channels.into_iter().find(|c| c.id == ch_id || c.platform == ch_id) else {
        return ActionOutcome::Continue { observation: format!("Posted to bot bus; channel '{ch_id}' not configured yet.") };
    };
    let channel = crate::agent_host::ops_extras::bot_daemon::hydrate_channel(
        &executor.app.state::<AppState>().paths,
        raw_channel,
    );
    executor.log(&format!("bot_message({} -> {})", channel.platform, channel.target));
    send_when_ready(executor.completions.clone(), async move {
        let res = dispatch_channel_message(&channel, &msg).await;
        let text = match res {
            Ok(ok) => format!("bot_message delivered on {}: {ok}", channel.platform),
            Err(err) => format!("bot_message channel error: {err}"),
        };
        Observation::new(text, Instant::now())
    });
    ActionOutcome::Async
}
