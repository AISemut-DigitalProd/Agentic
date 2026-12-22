use super::store::GoalStore;
use super::types::{EvidenceLink, Goal};
use crate::replay::ReplayStore;

pub const UNKNOWN_REPLAY_RUN_ERROR: &str = "No recorded replay run with that id.";
pub const UNKNOWN_REPLAY_STEP_ERROR: &str = "That replay run has no step with that index.";

impl GoalStore {
    pub fn link_replay_evidence(
        &self,
        goal_id: &str,
        card_id: &str,
        link: EvidenceLink,
        replay: &ReplayStore,
        now: u64,
    ) -> Result<Goal, String> {
        validate_link(&link, replay)?;
        self.link_evidence(goal_id, card_id, link, now)
    }
}

fn validate_link(link: &EvidenceLink, replay: &ReplayStore) -> Result<(), String> {
    if replay.timeline(&link.run_id).is_empty() {
        return Err(UNKNOWN_REPLAY_RUN_ERROR.to_string());
    }
    match link.step {
        Some(step) if replay.step(&link.run_id, step).is_none() => {
            Err(UNKNOWN_REPLAY_STEP_ERROR.to_string())
        }
        _ => Ok(()),
    }
}
