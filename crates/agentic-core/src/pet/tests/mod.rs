mod actions;
mod bubble;
mod care;
mod interrupt;
mod persistence;
mod placement;
mod prefs;
mod ticking;

use super::PetState;

pub const START: u64 = 1_000;

pub fn state_at(now: u64) -> PetState {
    PetState {
        last_updated_at: Some(now),
        ..PetState::default()
    }
}
