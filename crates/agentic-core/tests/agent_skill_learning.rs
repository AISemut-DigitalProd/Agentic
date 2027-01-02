#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/skill_support.rs"]
mod skill_support;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use std::fs;
use std::time::Instant;

use replies::{reply_with_call, text_reply};
use serde_json::json;
use skill_support::{library, run, use_call, write_skill};
use stub_ports::{STOP_ACTION, tool_contents};
use stub_runtime::run_task;

const SELF_LEARN_STEPS: usize = 6;
const LONG_TICKS: usize = 60;

fn done_reply() -> agentic_core::llm::ChatReply {
    text_reply("{\"action\":\"done\",\"summary\":\"ok\"}")
}

#[test]
fn learn_skill_waits_for_approval_then_crystallizes() {
    let (_dir, lib) = library();
    let arguments = json!({
        "name": "Checkout Flow", "description": "Pay", "steps": ["Open cart"], "tags": ["shop"]
    });
    let (mut rt, ui) = run(&lib, vec![reply_with_call("learn_skill", arguments)]);
    assert!(rt.state.pending_approval.is_some());
    rt.allow_pending(false, Instant::now());
    let path = lib.dir().join("checkout-flow.md");
    assert!(fs::read_to_string(&path).unwrap().contains("1. Open cart"));
    assert_eq!(lib.ledger()["checkout-flow"].revisions, 1);
    assert!(rt.state.skill_touched);
    let log = format!("🎓 learn_skill 'checkout-flow' → {}", path.display());
    assert!(ui.lines().contains(&log));
}

#[test]
fn learn_skill_rejects_missing_fields_after_approval() {
    let (_dir, lib) = library();
    let call = reply_with_call("learn_skill", json!({"name": "x", "description": "d"}));
    let (mut rt, _) = run(&lib, vec![call]);
    rt.allow_pending(false, Instant::now());
    assert_eq!(
        tool_contents(&rt)[0],
        "learn_skill needs name, description, and at least one step."
    );
}

#[test]
fn evolve_and_patch_are_gated_and_record_revisions() {
    let (_dir, lib) = library();
    write_skill(&lib, "demo", "# Demo\nKlik bayar.\n");
    let evolve = reply_with_call("evolve_skill", json!({"name": "demo", "lesson": "Tunggu."}));
    let (mut rt, _) = run(&lib, vec![evolve]);
    assert!(rt.state.pending_approval.is_some());
    assert!(
        !fs::read_to_string(lib.dir().join("demo.md"))
            .unwrap()
            .contains("Tunggu.")
    );
    rt.allow_pending(false, Instant::now());
    assert!(
        fs::read_to_string(lib.dir().join("demo.md"))
            .unwrap()
            .contains("- Tunggu.")
    );

    let arguments = json!({"name": "demo", "target": "Klik bayar.", "replacement": "Klik OK."});
    let (mut rt, _) = run(&lib, vec![reply_with_call("patch_skill", arguments)]);
    assert!(rt.state.pending_approval.is_some());
    rt.allow_pending(false, Instant::now());
    assert!(
        fs::read_to_string(lib.dir().join("demo.md"))
            .unwrap()
            .contains("Klik OK.")
    );
    let stats = &lib.ledger()["demo"];
    assert_eq!(stats.revisions, 2);
    assert_eq!(
        stats.learned_notes,
        ["evolved: Tunggu.", "patched: Klik bayar."]
    );
}

#[test]
fn evolve_unknown_skill_reports_it() {
    let (_dir, lib) = library();
    let evolve = reply_with_call("evolve_skill", json!({"name": "ghost", "lesson": "x"}));
    let (mut rt, _) = run(&lib, vec![evolve]);
    rt.allow_pending(false, Instant::now());
    assert_eq!(
        tool_contents(&rt)[0],
        "evolve_skill: skill 'ghost' was not found in AISemut_Agentic's skills_dir."
    );
}

#[test]
fn use_then_done_records_use_and_success() {
    let (_dir, lib) = library();
    write_skill(&lib, "demo", "# Demo\n");
    let (rt, _) = run(&lib, vec![use_call("demo"), done_reply()]);
    let stats = &lib.ledger()["demo"];
    assert_eq!((stats.uses, stats.successes, stats.failures), (1, 1, 0));
    assert!(rt.state.active_skills.is_empty());
}

#[test]
fn use_skill_shows_known_pitfalls() {
    let (_dir, lib) = library();
    write_skill(&lib, "demo", "# Demo\n");
    lib.record_failure_lesson("demo", "Dialog muncul dua kali");
    let (rt, _) = run(&lib, vec![use_call("demo")]);
    let content = &tool_contents(&rt)[0];
    assert!(content.ends_with("\n\nKnown pitfalls from past runs:\n- Dialog muncul dua kali"));
}

#[test]
fn stop_outcome_records_failure_lesson() {
    let (_dir, lib) = library();
    write_skill(&lib, "demo", "# Demo\n");
    let stop = text_reply(&format!("{{\"action\":\"{STOP_ACTION}\"}}"));
    run(&lib, vec![use_call("demo"), stop]);
    let stats = &lib.ledger()["demo"];
    assert_eq!(stats.failures, 1);
    let lesson = stats.last_error.as_deref().unwrap();
    assert!(
        lesson.starts_with("Run stopped at step 2 before completion ("),
        "{lesson}"
    );
}

#[test]
fn long_successful_run_writes_a_learned_skill_file() {
    let (_dir, lib) = library();
    let mut replies: Vec<_> = (0..SELF_LEARN_STEPS)
        .map(|n| text_reply(&format!("{{\"action\":\"probe\",\"n\":{n}}}")))
        .collect();
    replies.push(done_reply());
    let skills = lib.clone();
    let (_, ui, _) = run_task("Rapikan laporan", replies, LONG_TICKS, |rt| {
        rt.with_skills(skills)
    });
    let path = lib.dir().join("rapikan-laporan.md");
    let saved = fs::read_to_string(&path).unwrap();
    assert!(saved.contains("Reusable procedure from a completed run: Rapikan laporan"));
    let log = "💡 Self-learning: skill draft 'rapikan-laporan' is ready — save it from Skills or call learn_skill to crystallize it.";
    assert!(ui.lines().contains(&log.to_string()));
    let created = format!("Skill created: {}", path.display());
    assert!(ui.lines().contains(&created));
}

#[test]
fn skill_stats_reports_ledger() {
    let (_dir, lib) = library();
    lib.record_use("demo");
    let (rt, ui) = run(&lib, vec![reply_with_call("skill_stats", json!({}))]);
    assert_eq!(
        tool_contents(&rt)[0],
        "- demo: used 1x (0 succeeded, 0 failed)"
    );
    assert!(ui.lines().contains(&"📊 skill_stats".to_string()));
}
