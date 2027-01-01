use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use agentic_core::llm::{
    CONNECT_TIMEOUT, ChatRequest, LlmClient, SwitchMode, configured_models, resolve_models,
};
use agentic_core::settings::{AppPaths, load_settings};
use agentic_core::swe::{
    SweBrain, SweBrainFuture, SweLedgerStore, SweRunLedger, create_github_pr,
    create_thread_worktree, default_ledger_dir, now_secs, prepare_pr_report, run_autonomous_loop,
};
use serde_json::json;

use crate::exec_cmd::{EXIT_OK, EXIT_RUNTIME, ExecOutcome, ExecRequest, exit_code_for_status};

struct CliSweBrain {
    paths: AppPaths,
    preferred_model: String,
}

impl SweBrain for CliSweBrain {
    fn propose_cycle(&self, prompt: String, prefer_strong: bool) -> SweBrainFuture {
        let paths = self.paths.clone();
        let pref = if prefer_strong { String::new() } else { self.preferred_model.clone() };
        Box::pin(async move {
            let settings = load_settings(&paths);
            let mut models = configured_models(settings.models.clone()).map_err(str::to_string)?;
            let http = reqwest::Client::builder().connect_timeout(CONNECT_TIMEOUT).build().unwrap_or_default();
            models = resolve_models(&http, models).await;
            if models.is_empty() {
                return Err("No configured LLM models found in MochiAgent settings.".into());
            }
            if !pref.is_empty() {
                if let Some(pos) = models.iter().position(|m| {
                    m.display_label().eq_ignore_ascii_case(&pref) || m.model.eq_ignore_ascii_case(&pref)
                }) {
                    let chosen = models.remove(pos);
                    models.insert(0, chosen);
                }
            }
            let req = ChatRequest {
                models,
                priority_count: 1,
                mode: SwitchMode::parse(&settings.ai_switch_mode),
                messages: vec![
                    json!({ "role": "system", "content": "You are MochiAgent headless SWE engine. Reply with strict JSON only." }),
                    json!({ "role": "user", "content": prompt }),
                ],
                tools: Vec::new(),
                auxiliary_label: settings.auxiliary_model.clone(),
                global_effort: None,
            };
            let reply = LlmClient::new(http).chat(req).await?;
            Ok(reply.content)
        })
    }
}

pub async fn run_exec(req: &ExecRequest) -> ExecOutcome {
    let cwd = req
        .cwd
        .as_deref()
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    if req.delegate_codex {
        return delegate_to_codex(req, &cwd);
    }
    let paths = AppPaths::from_env();
    let store = SweLedgerStore::new(default_ledger_dir(&paths.data_dir));
    let id = format!("cli-{}", now_secs());
    let (repo_root, ws, base_branch, branch, wt_path) = if req.worktree {
        match create_thread_worktree(&cwd, &id, req.base_branch.as_deref()) {
            Ok((root, wt, base, br)) => (
                root.to_string_lossy().into_owned(),
                wt.to_string_lossy().into_owned(),
                base,
                br,
                wt.to_string_lossy().into_owned(),
            ),
            Err(err) => return finish_error(req, &format!("Worktree setup failed: {err}")),
        }
    } else {
        let s = cwd.to_string_lossy().into_owned();
        (s.clone(), s, String::new(), String::new(), String::new())
    };

    let mut ledger = SweRunLedger::new(
        id.clone(),
        req.task.chars().take(56).collect(),
        req.task.clone(),
        ws.clone(),
        req.verify_cmd.clone().unwrap_or_default(),
    );
    ledger.repo_root = repo_root;
    ledger.base_branch = base_branch.clone();
    ledger.branch = branch.clone();
    ledger.worktree_path = wt_path;
    ledger.max_cycles = req.max_cycles;
    ledger.max_minutes = req.timeout_mins;

    emit_event(req.json_events, "thread.started", json!({ "id": id, "workspace": ws, "branch": branch }));

    let brain = Arc::new(CliSweBrain { paths, preferred_model: req.model.clone().unwrap_or_default() });
    let json_flag = req.json_events;
    let loop_res = run_autonomous_loop(&mut ledger, &store, brain, Arc::new(AtomicBool::new(false)), |u| {
        let last = u.cycles.last().map(|c| json!({
            "cycle": c.cycle, "summary": c.summary, "verify_ok": c.verify_ok, "duration_ms": c.duration_ms
        }));
        emit_event(json_flag, "cycle.update", json!({ "id": u.id, "status": u.status, "cycle": u.current_cycle, "last": last }));
    })
    .await;

    if let Err(err) = loop_res {
        return finish_error(req, &err);
    }

    let mut pr_url = String::new();
    if req.pr_draft && ledger.status == "needs_review" && !ledger.branch.is_empty() {
        let wt = PathBuf::from(&ledger.worktree_path);
        if let Ok(prep) = prepare_pr_report(&wt, &ledger.base_branch, Some(&ledger))
            && prep.ready
            && let Ok(url) = create_github_pr(&wt, &ledger.base_branch, &ledger.branch, &prep.suggested_title, &prep.suggested_body, true)
        {
            pr_url = url.clone();
            ledger.pr_url = url.clone();
            let _ = store.save(&ledger);
            emit_event(req.json_events, "pr.created", json!({ "id": ledger.id, "url": url, "draft": true }));
        }
    }

    let summary = ledger
        .cycles
        .last()
        .map(|c| format!("[{}] Cycle #{} ({}): {}", ledger.status, c.cycle, if c.verify_ok { "PASS" } else { "FAIL" }, c.summary))
        .unwrap_or_else(|| format!("[{}] {}", ledger.status, ledger.last_error));
    let exit_code = exit_code_for_status(&ledger.status);
    write_last_message(req, &summary);
    emit_event(req.json_events, "run.finished", json!({
        "id": ledger.id, "status": ledger.status, "exit_code": exit_code, "summary": summary, "pr_url": pr_url
    }));
    if !req.json_events {
        println!("{summary}");
    }
    ExecOutcome { exit_code, status: ledger.status, summary, pr_url }
}

fn delegate_to_codex(req: &ExecRequest, cwd: &Path) -> ExecOutcome {
    let mut cmd = Command::new("codex");
    cmd.arg("exec").arg("-C").arg(cwd);
    if req.json_events { cmd.arg("--json"); }
    if let Some(out) = &req.output_last_message { cmd.arg("-o").arg(out); }
    cmd.arg(&req.task);
    let Ok(out) = cmd.stdin(Stdio::null()).output() else {
        return finish_error(req, "codex CLI not found in PATH.");
    };
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    let code = out.status.code().unwrap_or(1) as u8;
    if !stdout.is_empty() { println!("{stdout}"); }
    if !stderr.is_empty() && !out.status.success() { eprintln!("{stderr}"); }
    ExecOutcome {
        exit_code: if out.status.success() { EXIT_OK } else { code.max(1) },
        status: if out.status.success() { "completed" } else { "failed" }.into(),
        summary: if stdout.is_empty() { stderr } else { stdout },
        pr_url: String::new(),
    }
}

fn finish_error(req: &ExecRequest, err: &str) -> ExecOutcome {
    emit_event(req.json_events, "run.error", json!({ "error": err }));
    if !req.json_events { eprintln!("{err}"); }
    write_last_message(req, err);
    ExecOutcome { exit_code: EXIT_RUNTIME, status: "error".into(), summary: err.into(), pr_url: String::new() }
}

fn emit_event(enabled: bool, kind: &str, data: serde_json::Value) {
    if enabled {
        println!("{}", json!({ "event": kind, "data": data }));
    }
}

fn write_last_message(req: &ExecRequest, text: &str) {
    if let Some(path) = &req.output_last_message {
        let _ = fs::write(path, text);
    }
}
