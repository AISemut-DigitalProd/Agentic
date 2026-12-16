#[path = "support/builtin_harness.rs"]
mod builtin_harness;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;

use std::time::Instant;

use agentic_core::agent::{AUTO_CONTINUE_OFF_LOG, AUTO_CONTINUE_OFF_STATUS, MilestoneStatus};
use builtin_harness::{plan_call, run, tool_contents};
use replies::{reply_with_call, reply_with_calls, text_reply};
use serde_json::json;

const TICKS: usize = 12;
const SKIPPED: &str = "Skipped while awaiting the user's answer. Reconsider after the reply.";

#[test]
fn ask_user_skips_queued_calls_and_pauses() {
    let mut reply = reply_with_calls(&["click", "ask_user", "type"]);
    reply.tool_calls[1].arguments =
        json!({"question": "Warna favorit?", "choices": ["Merah", "Biru"]});
    let (rt, ui, _) = run(vec![reply], TICKS);
    assert!(!rt.state.running);
    assert_eq!(rt.state.status_text, "Waiting for your reply");
    assert_eq!(
        rt.state.question.as_ref().unwrap().choices,
        ["Merah", "Biru"]
    );
    let tools = tool_contents(&rt);
    assert_eq!(tools.len(), 3);
    assert!(tools[0].starts_with("Waiting for the user's reply to {"));
    assert_eq!(tools[1], SKIPPED);
    assert_eq!(tools[2], SKIPPED);
    assert!(ui.lines().contains(&"❓ Warna favorit?".to_string()));
}

#[test]
fn ask_user_then_answer_resumes() {
    let ask = reply_with_call("ask_user", json!({"question": "Warna favorit?"}));
    let (mut rt, _, llm) = run(vec![ask], TICKS);
    let done = reply_with_call("done", json!({"summary": "biru"}));
    llm.0.lock().unwrap().push_back(done);
    let now = Instant::now();
    rt.chat("SYS", "Biru", now);
    assert!(rt.state.question.is_none() && rt.state.running);
    for _ in 0..TICKS {
        rt.tick(now);
    }
    let answered = rt
        .state
        .messages
        .iter()
        .any(|m| m["content"] == "User answer: Biru");
    assert!(answered);
    assert_eq!(rt.state.status_text, "Done");
}

#[test]
fn ask_user_without_question_is_rejected() {
    let (rt, _, _) = run(vec![reply_with_call("ask_user", json!({}))], TICKS);
    assert_eq!(
        tool_contents(&rt)[0],
        "Supply a nonempty question to ask_user."
    );
}

#[test]
fn need_continuation_pauses_with_auto_continue_message() {
    let reply = text_reply("{\"status\":\"NEED_CONTINUATION\",\"next\":\"isi form\"}");
    let (rt, ui, _) = run(vec![reply], TICKS);
    assert!(rt.state.paused && !rt.state.running);
    assert_eq!(rt.state.status_text, AUTO_CONTINUE_OFF_STATUS);
    assert!(ui.lines().contains(&AUTO_CONTINUE_OFF_LOG.to_string()));
    let saved = rt.state.need_continuation.as_ref().unwrap();
    assert_eq!(saved["next"], "isi form");
}

#[test]
fn hydrate_lists_milestones() {
    let ask = reply_with_call(
        "ask_user",
        json!({"question": "Lanjut?", "choices": ["Ya"]}),
    );
    let (rt, _, _) = run(vec![plan_call(), ask], TICKS);
    let payload = rt.hydrate_payload();
    assert_eq!(payload["milestones"][0]["title"], "Buka");
    assert_eq!(payload["milestones"][0]["status"], "in_progress");
    assert_eq!(payload["question"]["id"], 1);
    assert_eq!(payload["question"]["choices"][0], "Ya");
}

#[test]
fn done_closes_in_progress_milestones_and_recall_is_builtin() {
    let recall = reply_with_call("recall_observation", json!({"id": "obs#3"}));
    let done = reply_with_call("done", json!({"summary": "beres"}));
    let (rt, ui, _) = run(vec![plan_call(), recall, done.clone(), done], TICKS);
    assert_eq!(rt.state.milestones[0].status, MilestoneStatus::Done);
    let tools = tool_contents(&rt);
    assert_eq!(tools[1], "[obs#3] Observasi 'obs#3' tidak ditemukan.");
    assert!(
        tools[2]
            .starts_with("VERIFY GATE: Masih ada milestone yang belum selesai: [Isi form, Kirim].")
    );
    assert_eq!(tools[3], "ok: done beres");
    assert!(ui.lines().contains(&"✅ beres".to_string()));
}

#[test]
fn system_prompt_is_rebuilt_with_runtime_state_each_step() {
    let (rt, _, _) = run(vec![plan_call()], TICKS);
    let system = rt.state.messages[0]["content"].as_str().unwrap();
    assert!(system.starts_with("\n\nSYS\n\n=== RUNTIME STATE ===\n- Job/Siklus aktif: #1"));
    assert!(system.contains("- Progres langkah siklus ini: 2/40"));
    assert!(system.contains("  0. [●] Buka (in_progress)\n  1. [○] Isi form (pending)"));
}
