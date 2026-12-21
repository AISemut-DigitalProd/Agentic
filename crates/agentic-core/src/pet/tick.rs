use super::catch_up::catch_up;
use super::state::{MAX_STAT, PetState, adjust};

pub const TICK_INTERVAL_SECS: u64 = 600;
pub const MAX_OFFLINE_SECS: u64 = 8 * 3600;
const SLEEP_ENERGY_GAIN: i32 = 5;
const SLEEP_FULLNESS_LOSS: i32 = 1;
const AWAKE_FULLNESS_LOSS: i32 = 2;
const AWAKE_ENERGY_LOSS: i32 = 1;
const AWAKE_HAPPINESS_LOSS: i32 = 1;

impl PetState {
    pub fn tick(&mut self, now_secs: u64) -> bool {
        let Some(last) = self.last_updated_at else {
            self.last_updated_at = Some(now_secs);
            return false;
        };
        let Some(result) = catch_up(
            last,
            now_secs,
            self.carry_secs,
            TICK_INTERVAL_SECS,
            MAX_OFFLINE_SECS,
        ) else {
            self.last_updated_at = Some(now_secs);
            return false;
        };
        self.carry_secs = result.carry;
        self.last_updated_at = Some(now_secs);
        for _ in 0..result.steps {
            self.advance_one_step();
        }
        let focus_finished = self.finish_focus(now_secs);
        result.steps > 0 || focus_finished
    }

    fn advance_one_step(&mut self) {
        if self.sleeping {
            self.energy = adjust(self.energy, SLEEP_ENERGY_GAIN);
            self.fullness = adjust(self.fullness, -SLEEP_FULLNESS_LOSS);
            if self.energy >= MAX_STAT {
                self.sleeping = false;
            }
            return;
        }
        self.fullness = adjust(self.fullness, -AWAKE_FULLNESS_LOSS);
        self.energy = adjust(self.energy, -AWAKE_ENERGY_LOSS);
        self.happiness = adjust(self.happiness, -AWAKE_HAPPINESS_LOSS);
    }

    fn finish_focus(&mut self, now_secs: u64) -> bool {
        match self.focus_until {
            Some(until) if now_secs >= until => {
                self.focus_until = None;
                true
            }
            _ => false,
        }
    }
}
