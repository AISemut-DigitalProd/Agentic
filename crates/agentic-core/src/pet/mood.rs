use serde::Serialize;

use super::state::PetState;

const TIRED_ENERGY_MAX: i32 = 20;
const ANGRY_FULLNESS_MAX: i32 = 15;
const SAD_HAPPINESS_MAX: i32 = 25;
const NERVOUS_FULLNESS_MAX: i32 = 35;
const NERVOUS_ENERGY_MAX: i32 = 35;
const AFFECTIONATE_HAPPINESS_MIN: i32 = 85;
const AFFECTIONATE_BOND_MIN: i32 = 70;
const SMILING_HAPPINESS_MIN: i32 = 75;
const ROOKIE_LEVEL: u32 = 10;
const CHAMPION_LEVEL: u32 = 25;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mood {
    Sleeping,
    Tired,
    Angry,
    Sad,
    Nervous,
    Affectionate,
    Smiling,
    Idle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Stage {
    Baby,
    Rookie,
    Champion,
}

impl PetState {
    pub fn mood(&self) -> Mood {
        if self.sleeping {
            return Mood::Sleeping;
        }
        if self.energy <= TIRED_ENERGY_MAX {
            return Mood::Tired;
        }
        if self.fullness <= ANGRY_FULLNESS_MAX {
            return Mood::Angry;
        }
        if self.happiness <= SAD_HAPPINESS_MAX {
            return Mood::Sad;
        }
        if self.fullness <= NERVOUS_FULLNESS_MAX || self.energy <= NERVOUS_ENERGY_MAX {
            return Mood::Nervous;
        }
        if self.happiness >= AFFECTIONATE_HAPPINESS_MIN && self.bond >= AFFECTIONATE_BOND_MIN {
            return Mood::Affectionate;
        }
        if self.happiness >= SMILING_HAPPINESS_MIN {
            return Mood::Smiling;
        }
        Mood::Idle
    }

    pub fn stage(&self) -> Stage {
        if self.level >= CHAMPION_LEVEL {
            return Stage::Champion;
        }
        if self.level >= ROOKIE_LEVEL {
            return Stage::Rookie;
        }
        Stage::Baby
    }
}
