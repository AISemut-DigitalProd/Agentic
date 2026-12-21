use serde::{Deserialize, Serialize};

use super::state::PetState;

pub const HUNGRY_FULLNESS_MAX: i32 = 30;
pub const BORED_HAPPINESS_MAX: i32 = 35;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CareNeed {
    Hungry,
    Play,
}

pub fn care_need(state: &PetState) -> Option<CareNeed> {
    if state.fullness <= HUNGRY_FULLNESS_MAX {
        return Some(CareNeed::Hungry);
    }
    if state.happiness <= BORED_HAPPINESS_MAX {
        return Some(CareNeed::Play);
    }
    None
}
