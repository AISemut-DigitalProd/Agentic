use agentic_core::agent::{Milestone, MilestoneStatus};
use agentic_core::checkpoint::{APPROVAL_EXPIRED, INTERRUPTED_CALL, close_dangling_tool_calls};
use agentic_core::handoff::{HandoffInput, HandoffState};
use serde_json::{Value, json};

fn milestone(title: &str, status: MilestoneStatus) -> Milestone {
    Milestone {
        title: title.into(),
        status,
        note: String::new(),
    }
}

fn input<'a>(action: Option<&'a Value>, milestones: &'a [Milestone]) -> HandoffInput<'a> {
    HandoffInput {
        action,
        original_goal: "Buat 2 slide",
        fallback_url: "https://www.canva.com/design/abc/edit",
        milestones,
        last_summary: "Slide 1 judul sudah ditulis",
        cycle_index: 2,
        reason: "soft step limit",
    }
}

#[test]
fn handoff_falls_back_to_milestones_and_renders_prompt() {
    let milestones = [
        milestone("Buka Canva", MilestoneStatus::Done),
        milestone("Buat slide 1", MilestoneStatus::InProgress),
        milestone("Buat slide 2", MilestoneStatus::Pending),
    ];
    let handoff = HandoffState::from_action(&input(None, &milestones));
    assert_eq!(handoff.completed_milestones, ["Buka Canva"]);
    assert_eq!(
        handoff.remaining_milestones,
        ["Buat slide 1", "Buat slide 2"]
    );
    assert_eq!(
        handoff.next_exact_action,
        "Lanjutkan milestone berikutnya: Buat slide 1"
    );
    let expected = "=== AUTO-CONTINUATION HANDOFF (Job #2) ===\nAlasan handoff: soft step limit\nTujuan utama (originalGoal): Buat 2 slide\nURL saat ini (currentUrl): https://www.canva.com/design/abc/edit\n\nMilestone selesai:\n- [x] Buka Canva\n\nRingkasan kondisi terakhir:\nSlide 1 judul sudah ditulis\n\nAksi tepat berikutnya (nextExactAction):\nLanjutkan milestone berikutnya: Buat slide 1\n\nMilestone tersisa:\n- [ ] Buat slide 1\n- [ ] Buat slide 2\n\nINSTRUKSI: Jangan ulangi pekerjaan yang sudah selesai. Langsung lanjutkan dari titik terakhir di halaman yang sudah terbuka.";
    assert_eq!(handoff.to_prompt(), expected);
}

#[test]
fn model_fields_win_over_fallbacks() {
    let action = json!({
        "current_url": "https://x.test",
        "completed_milestones": ["A", " "],
        "remaining_milestones": [],
        "current_state_summary": "di halaman 2",
        "next_exact_action": "klik Next"
    });
    let handoff = HandoffState::from_action(&input(Some(&action), &[]));
    assert_eq!(handoff.current_url, "https://x.test");
    assert_eq!(handoff.completed_milestones, ["A"]);
    assert!(handoff.remaining_milestones.is_empty());
    assert_eq!(handoff.next_exact_action, "klik Next");
    assert!(
        handoff
            .to_prompt()
            .contains("Milestone tersisa:\n- Selesaikan verifikasi akhir lalu panggil done")
    );
}

#[test]
fn empty_handoff_uses_default_next_action() {
    let handoff = HandoffState::from_action(&input(None, &[]));
    assert_eq!(
        handoff.next_exact_action,
        "Inspect the current page and continue until the task is complete."
    );
    assert!(
        handoff
            .to_prompt()
            .contains("Milestone selesai:\n- (none yet)")
    );
}

#[test]
fn dangling_tool_calls_are_answered_after_restore() {
    let call = |id: &str| json!({"id": id, "type": "function", "function": {"name": "click", "arguments": "{}"}});
    let mut messages = vec![
        json!({"role": "assistant", "content": null, "tool_calls": [call("a"), call("b"), call("c")]}),
        json!({"role": "tool", "tool_call_id": "a", "content": "ok"}),
    ];
    close_dangling_tool_calls(&mut messages, true);
    assert_eq!(messages[2]["tool_call_id"], "b");
    assert_eq!(messages[2]["content"], INTERRUPTED_CALL);
    assert_eq!(messages[3]["content"], APPROVAL_EXPIRED);
    close_dangling_tool_calls(&mut messages, true);
    assert_eq!(messages.len(), 4);
}
