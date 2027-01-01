use std::path::PathBuf;

use agentic_core::checkpoint::{CliGit, ShadowCheckpoints};
use agentic_core::swe::{FileEditOp, apply_multi_patch, build_repo_map, format_repo_map};
use serde_json::Value;
use tauri::Manager;

use crate::agent_host::PageExecutor;
use crate::agent_host::ops_extras::ops_ide::resolve_workspace;
use crate::state::AppState;
use agentic_core::agent::ActionOutcome;

fn target_workspace(executor: &PageExecutor, action: &Value) -> PathBuf {
    if let Some(raw) = action["path"].as_str().map(str::trim).filter(|s| !s.is_empty()) {
        let p = PathBuf::from(raw);
        if p.is_dir() {
            return p;
        }
    }
    resolve_workspace(&executor.app.state::<AppState>().paths)
}

pub fn repo_map_tool(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let ws = target_workspace(executor, action);
    let query = action["query"].as_str();
    let max_files = action["max_files"].as_u64().unwrap_or(60) as usize;
    executor.log(&format!("repo_map({})", ws.display()));
    let report = build_repo_map(&ws, query, max_files, 12);
    ActionOutcome::Continue { observation: format_repo_map(&report) }
}

pub fn multi_patch_tool(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let ws = target_workspace(executor, action);
    let Ok(ops) = serde_json::from_value::<Vec<FileEditOp>>(action["ops"].clone()) else {
        return ActionOutcome::Continue { observation: "apply_multi_patch: invalid ops array.".into() };
    };
    let paths = executor.app.state::<AppState>().paths.clone();
    let shadow = ShadowCheckpoints::new(paths.shadow_dir().join("swe"), ws.clone(), Box::new(CliGit));
    let step = shadow.next_checkpoint_step("swe-patch");
    let pre_paths: Vec<PathBuf> = ops
        .iter()
        .filter_map(|op| match op {
            FileEditOp::Create { path, .. }
            | FileEditOp::Write { path, .. }
            | FileEditOp::Replace { path, .. }
            | FileEditOp::Delete { path } => Some(ws.join(path)),
            FileEditOp::Rename { from, .. } => Some(ws.join(from)),
        })
        .collect();
    let _ = shadow.checkpoint_before_step("swe-patch", step, &pre_paths);
    executor.log(&format!("apply_multi_patch({} ops)", ops.len()));
    let obs = match apply_multi_patch(&ws, &ops) {
        Ok(res) => {
            let details: Vec<String> = res
                .files
                .iter()
                .map(|f| format!("- {} [{}] (+{}/-{})", f.path, f.action, f.added, f.removed))
                .collect();
            format!(
                "apply_multi_patch ok (shadow #{step}, {} files, +{} / -{}):\n{}",
                res.files_changed, res.total_added, res.total_removed, details.join("\n")
            )
        }
        Err(err) => format!("apply_multi_patch error: {err}"),
    };
    ActionOutcome::Continue { observation: obs }
}

pub fn autonomous_run_tool(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let payload = serde_json::json!({
        "title": action["title"],
        "goal": action["goal"],
        "workspace": action["workspace"],
        "baseBranch": action["base_branch"],
        "verifyCmd": action["verify_cmd"],
        "maxCycles": action["max_cycles"],
        "useWorktree": action["use_worktree"].as_bool().unwrap_or(true),
    });
    executor.log("swe_autonomous_run()");
    crate::agent_host::ops_extras::ops_swe::handle(&executor.app, "sweStart", &payload);
    ActionOutcome::Continue {
        observation: "Started autonomous SWE worktree thread. Track progress and review diffs in Automation -> Engineering Queue.".into(),
    }
}
