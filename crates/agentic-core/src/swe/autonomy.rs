use std::collections::hash_map::DefaultHasher;
use std::future::Future;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::Deserialize;

use super::ledger::{CycleRecord, SweLedgerStore, SweRunLedger, now_secs};
use super::multi_patch::{FileEditOp, apply_multi_patch};
use super::repo_map::{build_repo_map, format_repo_map};
use super::verify_detect::{detect_verify_profile, run_verify_cmd};
use crate::ide::strip_code_fences;

pub type SweBrainFuture = Pin<Box<dyn Future<Output = Result<String, String>> + Send>>;

pub trait SweBrain: Send + Sync {
    fn propose_cycle(&self, prompt: String, prefer_strong: bool) -> SweBrainFuture;
}

#[derive(Debug, Deserialize)]
struct CycleProposal {
    #[serde(default)]
    summary: String,
    #[serde(default)]
    done: bool,
    #[serde(default)]
    ops: Vec<FileEditOp>,
}

pub async fn run_autonomous_loop<F>(
    ledger: &mut SweRunLedger,
    store: &SweLedgerStore,
    brain: Arc<dyn SweBrain>,
    cancel: Arc<AtomicBool>,
    mut on_update: F,
) -> Result<(), String>
where
    F: FnMut(&SweRunLedger) + Send,
{
    let ws = Path::new(&ledger.workspace).to_path_buf();
    if !ws.is_dir() {
        ledger.status = "failed".into();
        ledger.last_error = format!("Workspace does not exist: {}", ws.display());
        ledger.touch();
        let _ = store.save(ledger);
        on_update(ledger);
        return Err(ledger.last_error.clone());
    }
    if ledger.verify_cmd.trim().is_empty() {
        let prof = detect_verify_profile(&ws);
        ledger.verify_cmd = if !prof.test_cmd.is_empty() { prof.test_cmd } else { prof.check_cmd };
    }
    ledger.status = "running".into();
    ledger.last_error.clear();
    ledger.touch();
    let _ = store.save(ledger);
    on_update(ledger);

    let deadline = Instant::now() + Duration::from_secs(ledger.max_minutes.clamp(1, 480) * 60);
    let mut prev_err_hash: u64 = 0;
    let mut repeat_err_count: u32 = 0;

    while ledger.current_cycle < ledger.max_cycles {
        if cancel.load(Ordering::Relaxed) {
            return save_state(ledger, store, "paused", "", &mut on_update);
        }
        if Instant::now() >= deadline {
            return save_state(ledger, store, "paused", "Time budget reached; resume anytime.", &mut on_update);
        }

        let cycle_no = ledger.current_cycle + 1;
        let t0 = Instant::now();
        let prefer_strong = repeat_err_count >= 1;
        let prompt = build_cycle_prompt(&ws, ledger, cycle_no, repeat_err_count);

        let raw = match brain.propose_cycle(prompt, prefer_strong).await {
            Ok(text) => text,
            Err(err) => {
                ledger.status = "failed".into();
                ledger.last_error = err.clone();
                ledger.touch();
                let _ = store.save(ledger);
                on_update(ledger);
                return Err(err);
            }
        };

        let proposal = parse_proposal(&raw);
        let mut touched = Vec::new();
        let mut patch_err = String::new();
        if !proposal.ops.is_empty() {
            match apply_multi_patch(&ws, &proposal.ops) {
                Ok(res) => touched = res.files.into_iter().map(|f| f.path).collect(),
                Err(err) => patch_err = err,
            }
        }

        let (verify_ok, verify_digest) = if !patch_err.is_empty() {
            (false, format!("Patch failed (rolled back): {patch_err}"))
        } else if ledger.verify_cmd.trim().is_empty() {
            (true, "No verify command configured.".into())
        } else {
            let cmd = ledger.verify_cmd.clone();
            let ws_c = ws.clone();
            let out = tokio::task::spawn_blocking(move || run_verify_cmd(&ws_c, &cmd, 180))
                .await
                .map_err(|e| e.to_string())?;
            (out.ok, out.digest)
        };

        ledger.current_cycle = cycle_no;
        ledger.cycles.push(CycleRecord {
            cycle: cycle_no,
            summary: if proposal.summary.is_empty() { format!("Cycle #{cycle_no}") } else { proposal.summary },
            files_touched: touched,
            verify_ok,
            verify_digest: verify_digest.clone(),
            duration_ms: t0.elapsed().as_millis() as u64,
            timestamp: now_secs(),
        });

        if verify_ok && (proposal.done || !ledger.verify_cmd.trim().is_empty()) {
            return save_state(ledger, store, "needs_review", "", &mut on_update);
        }

        let h = hash_str(&verify_digest);
        if h == prev_err_hash { repeat_err_count += 1; } else { prev_err_hash = h; repeat_err_count = 1; }
        if repeat_err_count >= 3 {
            let msg = format!("Same verification failure repeated 3x: {verify_digest}");
            return save_state(ledger, store, "stagnated", &msg, &mut on_update);
        }

        ledger.touch();
        let _ = store.save(ledger);
        on_update(ledger);
    }

    let msg = format!("Reached max_cycles ({}) without passing verification.", ledger.max_cycles);
    save_state(ledger, store, "failed", &msg, &mut on_update)
}

fn save_state<F: FnMut(&SweRunLedger)>(
    ledger: &mut SweRunLedger,
    store: &SweLedgerStore,
    status: &str,
    err: &str,
    on_update: &mut F,
) -> Result<(), String> {
    ledger.status = status.into();
    ledger.last_error = err.into();
    ledger.touch();
    let _ = store.save(ledger);
    on_update(ledger);
    Ok(())
}

fn build_cycle_prompt(ws: &Path, ledger: &SweRunLedger, cycle_no: u32, repeats: u32) -> String {
    let map = format_repo_map(&build_repo_map(ws, None, 40, 8));
    let recent: String = ledger.cycles.iter().rev().take(3).rev()
        .map(|c| format!("- Cycle #{}: {} | verify_ok={} | {}", c.cycle, c.summary, c.verify_ok, c.verify_digest))
        .collect::<Vec<_>>()
        .join("\n");
    let replan = if repeats >= 1 {
        "\nIMPORTANT: The previous failure repeated. Change strategy and inspect root cause carefully before patching."
    } else { "" };
    format!(
        "Autonomous SWE Cycle {cycle_no}/{}.\nGoal: {}\nVerify cmd: {}\n\n{}\n\nRecent cycles:\n{}{replan}\n\n\
         Respond ONLY with strict JSON: {{\"summary\":\"...\",\"done\":true|false,\"ops\":[{{\"op\":\"replace|create|write|rename|delete\",...}}]}}",
        ledger.max_cycles, ledger.goal, ledger.verify_cmd, map,
        if recent.is_empty() { "(first cycle)" } else { &recent }
    )
}

fn parse_proposal(raw: &str) -> CycleProposal {
    let cleaned = strip_code_fences(raw);
    if let Ok(p) = serde_json::from_str::<CycleProposal>(&cleaned) {
        return p;
    }
    if let (Some(s), Some(e)) = (cleaned.find('{'), cleaned.rfind('}'))
        && let Ok(p) = serde_json::from_str::<CycleProposal>(&cleaned[s..=e])
    {
        return p;
    }
    CycleProposal { summary: cleaned.chars().take(180).collect(), done: false, ops: Vec::new() }
}

fn hash_str(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.trim().hash(&mut h);
    h.finish()
}
