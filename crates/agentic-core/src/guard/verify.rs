use crate::agent::{AgentState, MilestoneStatus};
pub use crate::ui_text::{EVIDENCE_GATE_LOG, MILESTONE_GATE_LOG};

pub const VERIFY_EVIDENCE_NAG: &str = "VERIFY GATE: no verification evidence yet for the changes you made. Run at least ONE real proof before done: `assert` (page text), `execute_python` (re-run the output + assert/print), `read_file`/`read_file_preview` (read back the written file), `list_workspace_files` (confirm the file exists), or `screen_text`/`inspect_visual` for native apps. Once you have evidence, call done and state the evidence. If it truly cannot be verified (permissions/credentials), write \"Unverified: <reason>\", then done.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyNag {
    pub message: String,
    pub log: &'static str,
}

pub fn verify_gate(state: &mut AgentState) -> Option<VerifyNag> {
    if state.verify_nagged {
        return None;
    }
    let pending: Vec<&str> = state
        .milestones
        .iter()
        .filter(|milestone| milestone.status == MilestoneStatus::Pending)
        .map(|milestone| milestone.title.as_str())
        .collect();
    let nag = if !pending.is_empty() {
        VerifyNag {
            message: format!(
                "VERIFY GATE: Unfinished milestones remain: [{}]. Complete and verify them first (or update their status via milestone_update) before calling done.",
                pending.join(", ")
            ),
            log: MILESTONE_GATE_LOG,
        }
    } else if state.state_changed && !state.verified {
        VerifyNag {
            message: VERIFY_EVIDENCE_NAG.to_string(),
            log: EVIDENCE_GATE_LOG,
        }
    } else {
        return None;
    };
    state.verify_nagged = true;
    Some(nag)
}
