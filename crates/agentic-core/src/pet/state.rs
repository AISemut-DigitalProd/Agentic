use serde::{Deserialize, Serialize};

use super::tick::TICK_INTERVAL_SECS;

pub const PET_VERSION: u32 = 1;
pub const MAX_STAT: i32 = 100;
pub const XP_PER_LEVEL: i32 = 100;
const MIN_STAT: i32 = 0;
const MAX_NAME_CHARS: usize = 24;
const DEFAULT_NAME: &str = "AISemut";
const DEFAULT_FULLNESS: i32 = 65;
const DEFAULT_ENERGY: i32 = 80;
const DEFAULT_HAPPINESS: i32 = 75;
const DEFAULT_BOND: i32 = 40;
const DEFAULT_XP: i32 = 25;
const DEFAULT_LEVEL: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PetCooldowns {
    #[serde(default)]
    pub feed: u64,
    #[serde(default)]
    pub play: u64,
    #[serde(default)]
    pub pet: u64,
    #[serde(default)]
    pub train: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PetState {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default = "default_name")]
    pub name: String,
    #[serde(default = "default_fullness")]
    pub fullness: i32,
    #[serde(default = "default_energy")]
    pub energy: i32,
    #[serde(default = "default_happiness")]
    pub happiness: i32,
    #[serde(default = "default_bond")]
    pub bond: i32,
    #[serde(default = "default_xp")]
    pub xp: i32,
    #[serde(default = "default_level")]
    pub level: u32,
    #[serde(default)]
    pub coins: u32,
    #[serde(default)]
    pub sleeping: bool,
    #[serde(default)]
    pub last_updated_at: Option<u64>,
    #[serde(default)]
    pub carry_secs: u64,
    #[serde(default)]
    pub last_daily_reward_date: Option<String>,
    #[serde(default)]
    pub cooldowns: PetCooldowns,
    #[serde(default)]
    pub focus_until: Option<u64>,
}

fn default_version() -> u32 {
    PET_VERSION
}

fn default_name() -> String {
    DEFAULT_NAME.to_string()
}

fn default_fullness() -> i32 {
    DEFAULT_FULLNESS
}

fn default_energy() -> i32 {
    DEFAULT_ENERGY
}

fn default_happiness() -> i32 {
    DEFAULT_HAPPINESS
}

fn default_bond() -> i32 {
    DEFAULT_BOND
}

fn default_xp() -> i32 {
    DEFAULT_XP
}

fn default_level() -> u32 {
    DEFAULT_LEVEL
}

pub fn adjust(value: i32, delta: i32) -> i32 {
    value.saturating_add(delta).clamp(MIN_STAT, MAX_STAT)
}

impl Default for PetState {
    fn default() -> Self {
        Self {
            version: PET_VERSION,
            name: default_name(),
            fullness: DEFAULT_FULLNESS,
            energy: DEFAULT_ENERGY,
            happiness: DEFAULT_HAPPINESS,
            bond: DEFAULT_BOND,
            xp: DEFAULT_XP,
            level: DEFAULT_LEVEL,
            coins: 0,
            sleeping: false,
            last_updated_at: None,
            carry_secs: 0,
            last_daily_reward_date: None,
            cooldowns: PetCooldowns::default(),
            focus_until: None,
        }
    }
}

impl PetState {
    pub fn sanitize(&mut self) {
        self.version = PET_VERSION;
        let trimmed = self.name.trim();
        self.name = if trimmed.is_empty() {
            default_name()
        } else {
            trimmed.chars().take(MAX_NAME_CHARS).collect()
        };
        self.fullness = adjust(self.fullness, 0);
        self.energy = adjust(self.energy, 0);
        self.happiness = adjust(self.happiness, 0);
        self.bond = adjust(self.bond, 0);
        self.level = self.level.max(DEFAULT_LEVEL);
        self.xp = self.xp.max(0);
        self.grant_xp(0);
        self.carry_secs %= TICK_INTERVAL_SECS;
    }

    pub fn grant_xp(&mut self, amount: i32) -> bool {
        self.xp = self.xp.saturating_add(amount).max(0);
        let mut leveled_up = false;
        while self.xp >= XP_PER_LEVEL {
            self.xp -= XP_PER_LEVEL;
            self.level = self.level.saturating_add(1);
            leveled_up = true;
        }
        leveled_up
    }
}
