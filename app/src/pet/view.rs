use agentic_core::pet::{Action, CareNeed, Mood, PetPrefs, SizeMode, Stage, care_need, today_ymd};
use serde::Serialize;

use super::clock::now_secs;
use super::host::PetRuntime;

#[derive(Clone, Serialize)]
pub struct CooldownView {
    feed: u64,
    play: u64,
    pet: u64,
    train: u64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PetView {
    name: String,
    stage: Stage,
    level: u32,
    xp: i32,
    coins: u32,
    satiety: i32,
    energy: i32,
    happiness: i32,
    bond: i32,
    sleeping: bool,
    mood: Mood,
    focus_remaining: u64,
    cooldowns: CooldownView,
    daily_ready: bool,
    prefs: PetPrefs,
    mode: SizeMode,
    care_need: Option<CareNeed>,
}

pub fn view_of(runtime: &PetRuntime) -> PetView {
    let now = now_secs();
    let state = &runtime.state;
    let daily_ready = state.last_daily_reward_date.as_deref() != Some(today_ymd(now).as_str());
    PetView {
        name: state.name.clone(),
        stage: state.stage(),
        level: state.level,
        xp: state.xp,
        coins: state.coins,
        satiety: state.fullness,
        energy: state.energy,
        happiness: state.happiness,
        bond: state.bond,
        sleeping: state.sleeping,
        mood: state.mood(),
        focus_remaining: state
            .focus_until
            .map(|until| until.saturating_sub(now))
            .unwrap_or_default(),
        cooldowns: CooldownView {
            feed: state.cooldown_remaining(Action::Feed, now),
            play: state.cooldown_remaining(Action::Play, now),
            pet: state.cooldown_remaining(Action::Pet, now),
            train: state.cooldown_remaining(Action::Train, now),
        },
        daily_ready,
        prefs: runtime.prefs,
        mode: runtime.mode,
        care_need: care_need(state),
    }
}
