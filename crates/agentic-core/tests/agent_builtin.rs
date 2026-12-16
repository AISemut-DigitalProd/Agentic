#[path = "support/builtin_harness.rs"]
mod builtin_harness;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use agentic_core::agent::{MAX_SCRATCHPAD, MilestoneStatus};
use builtin_harness::{plan_call, run};
use replies::{reply_with_call, text_reply};
use serde_json::json;
use stub_ports::{Runtime, tool_contents};

const TICKS: usize = 12;
const LONG_TICKS: usize = 60;

fn statuses(rt: &Runtime) -> Vec<MilestoneStatus> {
    rt.state.milestones.iter().map(|m| m.status).collect()
}

#[test]
fn plan_marks_first_in_progress() {
    let (rt, ui, _) = run(vec![plan_call()], TICKS);
    use MilestoneStatus::{InProgress, Pending};
    assert_eq!(statuses(&rt), [InProgress, Pending, Pending]);
    let log = "🗺 Plan (3 milestones): Buka → Isi form → Kirim".to_string();
    assert!(ui.lines().contains(&log));
    assert_eq!(
        tool_contents(&rt)[0],
        "Plan (3 milestones) saved. Success criteria: terkirim. Start milestone 0 and update it via milestone_update when done."
    );
}

#[test]
fn milestone_done_advances_next() {
    let update = reply_with_call("milestone_update", json!({"index": 0, "status": "done"}));
    let (rt, ui, _) = run(vec![plan_call(), update], TICKS);
    use MilestoneStatus::{Done, InProgress, Pending};
    assert_eq!(statuses(&rt), [Done, InProgress, Pending]);
    assert!(
        ui.lines()
            .contains(&"📌 Milestone 1 [done]: Buka".to_string())
    );
    assert_eq!(tool_contents(&rt)[1], "ok: Milestone 1 [done]: Buka");
}

#[test]
fn milestone_by_title() {
    let arguments = json!({"title": "isi FORM", "status": "failed", "note": "captcha"});
    let update = reply_with_call("milestone_update", arguments);
    let (rt, _, _) = run(vec![plan_call(), update], TICKS);
    assert_eq!(rt.state.milestones[1].status, MilestoneStatus::Failed);
    assert_eq!(rt.state.milestones[1].note, "captcha");
}

#[test]
fn todo_add_done_list() {
    let (rt, _, _) = run(
        vec![text_reply("{\"action\":\"todo\",\"op\":\"list\"}")],
        TICKS,
    );
    let last = rt.state.messages.last().unwrap();
    assert_eq!(last["content"], "Todo masih kosong.");
    let replies = vec![
        reply_with_call("todo", json!({"op": "add", "text": "Cek harga"})),
        reply_with_call("todo", json!({"op": "done", "index": 0})),
        reply_with_call("todo", json!({"op": "done", "index": 5})),
        reply_with_call("todo", json!({"op": "list"})),
    ];
    let (rt, _, _) = run(replies, TICKS);
    assert_eq!(
        tool_contents(&rt),
        [
            "Todo ditambah: Cek harga",
            "Todo #0 selesai: Cek harga",
            "Todo #5 tidak ditemukan.",
            "[0] Done Cek harga"
        ]
    );
}

#[test]
fn note_dedupes_and_caps_16() {
    let mut replies: Vec<_> = (0..20)
        .map(|i| reply_with_call("note", json!({"fact": format!("fakta {i}")})))
        .collect();
    replies.push(reply_with_call("note", json!({"text": "fakta 19"})));
    let (rt, ui, _) = run(replies, LONG_TICKS);
    assert_eq!(rt.state.scratchpad.len(), MAX_SCRATCHPAD);
    assert_eq!(rt.state.scratchpad[0], "fakta 4");
    assert!(ui.lines().contains(&"📝 Note: fakta 19".to_string()));
    let last = tool_contents(&rt).pop().unwrap();
    assert_eq!(
        last,
        "Saved to working memory (16 facts). Continue next action."
    );
}
