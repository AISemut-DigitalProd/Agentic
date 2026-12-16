use agentic_core::agent::{AgentState, Milestone, MilestoneStatus};
use agentic_core::guard::{
    EVIDENCE_GATE_LOG, MILESTONE_GATE_LOG, VERIFY_EVIDENCE_NAG, verify_gate,
};

fn milestone(title: &str, status: MilestoneStatus) -> Milestone {
    Milestone {
        title: title.into(),
        status,
        note: String::new(),
    }
}

#[test]
fn clean_run_passes_the_gate() {
    let mut state = AgentState::default();
    assert_eq!(verify_gate(&mut state), None);
    assert!(!state.verify_nagged);
}

#[test]
fn pending_milestones_are_named_once() {
    let mut state = AgentState {
        milestones: vec![
            milestone("Buka", MilestoneStatus::Done),
            milestone("Isi", MilestoneStatus::Pending),
            milestone("Kirim", MilestoneStatus::Pending),
        ],
        ..AgentState::default()
    };
    let nag = verify_gate(&mut state).unwrap();
    assert!(
        nag.message
            .starts_with("VERIFY GATE: Masih ada milestone yang belum selesai: [Isi, Kirim].")
    );
    assert_eq!(nag.log, MILESTONE_GATE_LOG);
    assert_eq!(verify_gate(&mut state), None);
}

#[test]
fn in_progress_milestones_do_not_block() {
    let mut state = AgentState {
        milestones: vec![milestone("Isi", MilestoneStatus::InProgress)],
        ..AgentState::default()
    };
    assert_eq!(verify_gate(&mut state), None);
}

#[test]
fn unverified_changes_ask_for_evidence() {
    let mut state = AgentState {
        state_changed: true,
        ..AgentState::default()
    };
    let nag = verify_gate(&mut state).unwrap();
    assert_eq!(nag.message, VERIFY_EVIDENCE_NAG);
    assert_eq!(nag.log, EVIDENCE_GATE_LOG);
    assert_eq!(verify_gate(&mut state), None);
}

#[test]
fn verified_changes_pass() {
    let mut state = AgentState {
        state_changed: true,
        verified: true,
        ..AgentState::default()
    };
    assert_eq!(verify_gate(&mut state), None);
}
