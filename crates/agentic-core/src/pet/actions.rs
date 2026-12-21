use super::action::{Action, ActionOutcome};
use super::daily::today_ymd;
use super::state::{PetCooldowns, PetState, adjust};

const DAILY_COINS: u32 = 10;
const DAILY_XP: i32 = 10;
const FOCUS_SECS: u64 = 25 * 60;

struct CareEffect {
    fullness: i32,
    energy: i32,
    happiness: i32,
    bond: i32,
    xp: i32,
    min_energy: i32,
    min_fullness: i32,
    animation: &'static str,
    blocked_animation: &'static str,
}

const FEED: CareEffect = CareEffect {
    fullness: 20,
    energy: 5,
    happiness: 5,
    bond: 3,
    xp: 5,
    min_energy: 0,
    min_fullness: 0,
    animation: "feed",
    blocked_animation: "idle",
};
const PLAY: CareEffect = CareEffect {
    fullness: -10,
    energy: -15,
    happiness: 25,
    bond: 10,
    xp: 15,
    min_energy: 15,
    min_fullness: 10,
    animation: "play",
    blocked_animation: "tired",
};
const PET: CareEffect = CareEffect {
    fullness: 0,
    energy: 0,
    happiness: 10,
    bond: 15,
    xp: 5,
    min_energy: 0,
    min_fullness: 0,
    animation: "petting",
    blocked_animation: "idle",
};
const TRAIN: CareEffect = CareEffect {
    fullness: -10,
    energy: -10,
    happiness: 5,
    bond: 5,
    xp: 30,
    min_energy: 10,
    min_fullness: 10,
    animation: "train",
    blocked_animation: "nervous",
};

impl PetCooldowns {
    fn last_used(&self, action: Action) -> u64 {
        match action {
            Action::Feed => self.feed,
            Action::Play => self.play,
            Action::Pet => self.pet,
            Action::Train => self.train,
            _ => 0,
        }
    }

    fn stamp(&mut self, action: Action, now_secs: u64) {
        match action {
            Action::Feed => self.feed = now_secs,
            Action::Play => self.play = now_secs,
            Action::Pet => self.pet = now_secs,
            Action::Train => self.train = now_secs,
            _ => {}
        }
    }
}

impl PetState {
    pub fn cooldown_remaining(&self, action: Action, now_secs: u64) -> u64 {
        let Some(duration) = action.cooldown_secs() else {
            return 0;
        };
        let last = self.cooldowns.last_used(action);
        if last == 0 || now_secs < last {
            return 0;
        }
        duration.saturating_sub(now_secs - last)
    }

    pub fn apply_action(&mut self, name: &str, now_secs: u64) -> ActionOutcome {
        self.tick(now_secs);
        let Some(action) = Action::parse(name) else {
            return ActionOutcome::rejected("idle", "Unknown action.".to_string());
        };
        if self.sleeping && !action.allowed_while_sleeping() {
            let message = format!("{} is sleeping. Wake it up first!", self.name);
            return ActionOutcome::rejected("sleep", message);
        }
        let remaining = self.cooldown_remaining(action, now_secs);
        if remaining > 0 {
            let message = format!("Wait {remaining} more seconds before doing that again!");
            return ActionOutcome::rejected("idle", message);
        }
        self.perform(action, now_secs)
    }

    fn perform(&mut self, action: Action, now_secs: u64) -> ActionOutcome {
        match action {
            Action::Feed => self.care(action, &FEED, now_secs),
            Action::Play => self.care(action, &PLAY, now_secs),
            Action::Pet => self.care(action, &PET, now_secs),
            Action::Train => self.care(action, &TRAIN, now_secs),
            Action::Sleep => self.start_sleep(),
            Action::Wake => self.wake_up(),
            Action::Daily => self.claim_daily(now_secs),
            Action::FocusStart => self.start_focus(now_secs),
            Action::FocusStop => self.stop_focus(),
        }
    }

    fn care(&mut self, action: Action, effect: &CareEffect, now_secs: u64) -> ActionOutcome {
        if self.energy < effect.min_energy || self.fullness < effect.min_fullness {
            let message = format!(
                "{} needs at least {} Energy and {} Fullness.",
                self.name, effect.min_energy, effect.min_fullness
            );
            return ActionOutcome::rejected(effect.blocked_animation, message);
        }
        self.fullness = adjust(self.fullness, effect.fullness);
        self.energy = adjust(self.energy, effect.energy);
        self.happiness = adjust(self.happiness, effect.happiness);
        self.bond = adjust(self.bond, effect.bond);
        self.cooldowns.stamp(action, now_secs);
        let leveled_up = self.grant_xp(effect.xp);
        let message = if leveled_up {
            format!(
                "{} reached Level {} ({:?})!",
                self.name,
                self.level,
                self.stage()
            )
        } else {
            format!("{} liked that! +{} XP", self.name, effect.xp)
        };
        ActionOutcome::accepted(effect.animation, message, leveled_up)
    }

    fn start_sleep(&mut self) -> ActionOutcome {
        self.sleeping = true;
        let message = format!("Zzz... {} is sleeping to recover energy.", self.name);
        ActionOutcome::accepted("sleep", message, false)
    }

    fn wake_up(&mut self) -> ActionOutcome {
        self.sleeping = false;
        let message = format!("Morning! {} is awake.", self.name);
        ActionOutcome::accepted("wink", message, false)
    }

    fn claim_daily(&mut self, now_secs: u64) -> ActionOutcome {
        let today = today_ymd(now_secs);
        if self.last_daily_reward_date.as_deref() == Some(today.as_str()) {
            let message = "Today's daily reward is already claimed.".to_string();
            return ActionOutcome::rejected("wink", message);
        }
        self.last_daily_reward_date = Some(today);
        self.coins = self.coins.saturating_add(DAILY_COINS);
        let leveled_up = self.grant_xp(DAILY_XP);
        let message = format!("Daily reward claimed! +{DAILY_COINS} coins, +{DAILY_XP} XP");
        ActionOutcome::accepted("daily", message, leveled_up)
    }

    fn start_focus(&mut self, now_secs: u64) -> ActionOutcome {
        self.focus_until = Some(now_secs + FOCUS_SECS);
        let message = "Focus Mode started.".to_string();
        ActionOutcome::accepted("focus", message, false)
    }

    fn stop_focus(&mut self) -> ActionOutcome {
        self.focus_until = None;
        ActionOutcome::accepted("smiling", "Focus Mode stopped.".to_string(), false)
    }
}
