use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use agentic_core::settings::{AppPaths, load_settings};
use agentic_core::swe::{
    SweBrain, SweBrainFuture, SweLedgerStore, SweRunLedger, create_thread_worktree,
    default_ledger_dir, detect_verify_profile, now_secs, run_autonomous_loop,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};
use tokio::sync::Semaphore;

use crate::agent_host::actions::orchestrate::call_worker_llm;
use crate::agent_host::ops_extras::ops_ide::resolve_workspace;
use crate::agent_host::panel_ui::emit;
use crate::state::AppState;

const MAX_PARALLEL_SWE: usize = 2;

fn cancel_map() -> &'static Mutex<HashMap<String, Arc<AtomicBool>>> {
    static MAP: OnceLock<Mutex<HashMap<String, Arc<AtomicBool>>>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

fn swe_gate() -> &'static Arc<Semaphore> {
    static GATE: OnceLock<Arc<Semaphore>> = OnceLock::new();
    GATE.get_or_init(|| Arc::new(Semaphore::new(MAX_PARALLEL_SWE)))
}

pub fn ledger_store(paths: &AppPaths) -> SweLedgerStore {
    SweLedgerStore::new(default_ledger_dir(&paths.data_dir))
}

struct AppSweBrain {
    paths: AppPaths,
    preferred_model: String,
}

impl SweBrain for AppSweBrain {
    fn propose_cycle(&self, prompt: String, prefer_strong: bool) -> SweBrainFuture {
        let paths = self.paths.clone();
        let model = if prefer_strong { String::new() } else { self.preferred_model.clone() };
        Box::pin(async move {
            let (text, _) = call_worker_llm(&paths, "software_engineer", &prompt, &model).await?;
            Ok(text)
        })
    }
}

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "swePage" => emit_swe_page(app, None, None),
        "sweStart" => start_thread(app, payload),
        "sweFollowUp" => follow_up_thread(app, payload),
        "swePause" => pause_thread(app, payload),
        "sweResume" => resume_thread(app, payload),
        _ => return false,
    }
    true
}

pub fn emit_swe_page(app: &AppHandle, notice: Option<String>, error: Option<String>) {
    let paths = &app.state::<AppState>().paths;
    let store = ledger_store(paths);
    let threads = store.list();
    let workspace = resolve_workspace(paths);
    let profile = detect_verify_profile(&workspace);
    let settings = load_settings(paths);
    let models: Vec<String> = settings.models.iter().map(|m| m.display_label().to_string()).collect();
    emit(app, "sweRender", json!({
        "threads": threads,
        "workspace": workspace.to_string_lossy().into_owned(),
        "defaultVerify": if !profile.test_cmd.is_empty() { profile.test_cmd } else { profile.check_cmd },
        "models": models,
        "notice": notice,
        "error": error,
    }));
}

pub fn spawn_swe_run(app: AppHandle, mut ledger: SweRunLedger, model: String) {
    let paths = app.state::<AppState>().paths.clone();
    let store = ledger_store(&paths);
    let cancel = Arc::new(AtomicBool::new(false));
    cancel_map().lock().unwrap_or_else(|e| e.into_inner()).insert(ledger.id.clone(), Arc::clone(&cancel));
    let _ = store.save(&ledger);
    emit_swe_page(&app, Some(format!("Queued SWE thread '{}'.", ledger.title)), None);

    tauri::async_runtime::spawn(async move {
        let _permit = swe_gate().clone().acquire_owned().await.ok();
        let brain = Arc::new(AppSweBrain { paths: paths.clone(), preferred_model: model });
        let app_c = app.clone();
        let _ = run_autonomous_loop(&mut ledger, &store, brain, cancel, move |updated| {
            emit_swe_page(&app_c, Some(format!("[{}] Cycle #{} ({})", updated.title, updated.current_cycle, updated.status)), None);
        })
        .await;
        cancel_map().lock().unwrap_or_else(|e| e.into_inner()).remove(&ledger.id);
        emit_swe_page(&app, Some(format!("Thread '{}' finished ({}).", ledger.title, ledger.status)), None);
    });
}

fn start_thread(app: &AppHandle, payload: &Value) {
    let paths = app.state::<AppState>().paths.clone();
    let title = payload["title"].as_str().unwrap_or_default().trim().to_string();
    let goal = payload["goal"].as_str().unwrap_or_default().trim().to_string();
    if goal.is_empty() {
        return emit_swe_page(app, None, Some("Goal is required to start an engineering thread.".into()));
    }
    let repo_raw = payload["workspace"].as_str().unwrap_or_default().trim();
    let repo = if repo_raw.is_empty() { resolve_workspace(&paths) } else { PathBuf::from(repo_raw) };
    if !repo.is_dir() {
        return emit_swe_page(app, None, Some(format!("Repository directory not found: {}", repo.display())));
    }
    let use_wt = payload["useWorktree"].as_bool().unwrap_or(true);
    let base_req = payload["baseBranch"].as_str();
    let id = format!("swe-{}", now_secs());
    let final_title = if title.is_empty() { goal.chars().take(48).collect() } else { title };
    let verify_cmd = payload["verifyCmd"].as_str().unwrap_or_default().trim().to_string();
    let model = payload["model"].as_str().unwrap_or_default().trim().to_string();

    let (repo_root, ws, base_branch, branch, wt_path) = if use_wt {
        match create_thread_worktree(&repo, &id, base_req) {
            Ok((root, wt, base, br)) => (
                root.to_string_lossy().into_owned(),
                wt.to_string_lossy().into_owned(),
                base,
                br,
                wt.to_string_lossy().into_owned(),
            ),
            Err(err) => return emit_swe_page(app, None, Some(format!("Worktree failed (or disable worktree for non-git dir): {err}"))),
        }
    } else {
        let s = repo.to_string_lossy().into_owned();
        (s.clone(), s, String::new(), String::new(), String::new())
    };

    let mut ledger = SweRunLedger::new(id, final_title, goal, ws, verify_cmd);
    ledger.repo_root = repo_root;
    ledger.base_branch = base_branch;
    ledger.branch = branch;
    ledger.worktree_path = wt_path;
    ledger.max_cycles = (payload["maxCycles"].as_u64().unwrap_or(15) as u32).clamp(1, 50);
    ledger.max_minutes = payload["maxMinutes"].as_u64().unwrap_or(60).clamp(1, 480);
    spawn_swe_run(app.clone(), ledger, model);
}

fn follow_up_thread(app: &AppHandle, payload: &Value) {
    let id = payload["id"].as_str().unwrap_or_default();
    let note = payload["instruction"].as_str().unwrap_or_default().trim();
    if note.is_empty() {
        return emit_swe_page(app, None, Some("Enter follow-up instructions.".into()));
    }
    let store = ledger_store(&app.state::<AppState>().paths);
    let Ok(mut ledger) = store.load(id) else {
        return emit_swe_page(app, None, Some(format!("Thread {id} not found.")));
    };
    ledger.goal = format!("{}\n\nFollow-up revision:\n{note}", ledger.goal);
    ledger.max_cycles = (ledger.current_cycle + 8).min(50);
    let model = payload["model"].as_str().unwrap_or_default().trim().to_string();
    spawn_swe_run(app.clone(), ledger, model);
}

fn pause_thread(app: &AppHandle, payload: &Value) {
    let id = payload["id"].as_str().unwrap_or_default();
    if let Some(flag) = cancel_map().lock().unwrap_or_else(|e| e.into_inner()).get(id) {
        flag.store(true, Ordering::Relaxed);
        return emit_swe_page(app, Some(format!("Pause requested for {id}.")), None);
    }
    emit_swe_page(app, None, Some(format!("Thread {id} is not currently running.")));
}

fn resume_thread(app: &AppHandle, payload: &Value) {
    let id = payload["id"].as_str().unwrap_or_default();
    let store = ledger_store(&app.state::<AppState>().paths);
    let Ok(mut ledger) = store.load(id) else {
        return emit_swe_page(app, None, Some(format!("Thread {id} not found.")));
    };
    if ledger.current_cycle >= ledger.max_cycles {
        ledger.max_cycles = (ledger.current_cycle + 8).min(50);
    }
    let model = payload["model"].as_str().unwrap_or_default().trim().to_string();
    spawn_swe_run(app.clone(), ledger, model);
}
