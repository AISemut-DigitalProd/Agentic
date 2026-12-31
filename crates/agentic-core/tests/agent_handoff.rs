#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/scripted.rs"]
mod scripted;

use std::time::Instant;

use agentic_core::agent::{AUTO_CONTINUE_OFF_LOG, AUTO_CONTINUE_OFF_STATUS, Continuation};
use agentic_core::settings::DEFAULT_MAX_CYCLES;
use scripted::{call, drive, scripted, scroll};
use serde_json::json;

const OFF: Continuation = Continuation {
    auto_continue: false,
    max_cycles: 0,
};

fn has_line(lines: &[String], wanted: &str) -> bool {
    lines.iter().any(|line| line == wanted)
}

#[test]
fn need_continuation_pauses_when_auto_continue_is_off() {
    let (rt, ui) = scripted(vec![call(
        "need_continuation",
        json!({"next_exact_action": "x"}),
    )]);
    let mut rt = rt.with_continuation(OFF);
    let now = Instant::now();
    rt.start("", "task", now);
    drive(&mut rt, now, 4);
    assert!(rt.state.paused && !rt.state.running);
    assert_eq!(rt.state.status_text, AUTO_CONTINUE_OFF_STATUS);
    assert!(has_line(&ui.lines(), AUTO_CONTINUE_OFF_LOG));
}

#[test]
fn soft_step_limit_starts_a_clean_next_job() {
    let (mut rt, ui) = scripted(vec![scroll(1), scroll(2), scroll(3)]);
    let now = Instant::now();
    rt.start("", "scroll the page", now);
    rt.state.max_steps = 2;
    drive(&mut rt, now, 10);
    assert_eq!(rt.state.cycle, 2);
    assert!(has_line(
        &ui.lines(),
        "↻ Auto-Continuing… Job #2 (soft step limit)"
    ));
    let note = rt.runtime_note(false);
    assert!(note.contains(
        "=== HANDOFF CONTEXT FROM THE PREVIOUS JOB ===\n- Original goal: scroll the page"
    ));
    assert!(rt.state.status_text.starts_with("Job #2 · Step 1/2"));
    assert_eq!(
        rt.hydrate_payload()["handoffNotice"],
        "Auto-Continuing… Job #2 (soft step limit)"
    );
}

#[test]
fn cycle_limit_pauses_instead_of_handing_off() {
    let (rt, ui) = scripted(vec![scroll(1), scroll(2)]);
    let mut rt = rt.with_continuation(Continuation {
        auto_continue: true,
        max_cycles: 1,
    });
    let now = Instant::now();
    rt.start("", "task", now);
    rt.state.max_steps = 1;
    drive(&mut rt, now, 8);
    assert!(rt.state.paused && !rt.state.running);
    assert_eq!(rt.state.cycle, 1);
    assert!(has_line(
        &ui.lines(),
        "⛔ Auto-Continuation cycle limit (1) reached — paused for review."
    ));
}

#[test]
fn context_limit_error_hands_off_when_history_is_short() {
    let (mut rt, ui) = scripted(vec![Err("413 request too large".into())]);
    let now = Instant::now();
    rt.start("", "task", now);
    drive(&mut rt, now, 2);
    assert!(has_line(
        &ui.lines(),
        "⚠ Limit API/konteks terdeteksi (413 request too large) — memicu Auto-Handoff…"
    ));
    assert_eq!(rt.state.cycle, 2);
}

#[test]
fn exhausted_model_retries_pause_without_starting_a_new_cycle() {
    let errors = (0..4)
        .map(|_| Err("connection reset".to_string()))
        .collect::<Vec<_>>();
    let (mut rt, ui) = scripted(errors);
    let now = Instant::now();
    rt.start("", "task", now);
    drive(&mut rt, now, 16);
    assert_eq!(rt.state.status_text, "Paused (model error)");
    assert_eq!(rt.state.cycle, 1);
    assert!(
        !ui.lines()
            .iter()
            .any(|line| line.contains("Auto-Continuing"))
    );
    assert!(
        ui.lines()
            .iter()
            .any(|line| line.contains("Model unavailable"))
    );
}

#[test]
fn an_overloaded_model_never_starts_another_cycle() {
    let errors = (0..12)
        .map(|_| Err("service may be temporarily overloaded".to_string()))
        .collect::<Vec<_>>();
    let (mut rt, ui) = scripted(errors);
    let now = Instant::now();
    rt.start("", "task", now);
    drive(&mut rt, now, 80);
    assert_eq!(rt.state.cycle, 1);
    assert!(
        !ui.lines()
            .iter()
            .any(|line| line.contains("Auto-Continuing"))
    );
}

#[test]
fn an_unset_cycle_limit_still_stops_the_run() {
    let replies = (1..=20).map(scroll).collect();
    let (rt, ui) = scripted(replies);
    let mut rt = rt.with_continuation(Continuation {
        auto_continue: true,
        max_cycles: 0,
    });
    let now = Instant::now();
    rt.start("", "task", now);
    rt.state.max_steps = 1;
    drive(&mut rt, now, 60);
    assert!(rt.state.paused && !rt.state.running);
    assert_eq!(rt.state.cycle, DEFAULT_MAX_CYCLES);
    let limit_log = format!(
        "⛔ Auto-Continuation cycle limit ({DEFAULT_MAX_CYCLES}) reached — paused for review."
    );
    assert!(has_line(&ui.lines(), &limit_log));
}
