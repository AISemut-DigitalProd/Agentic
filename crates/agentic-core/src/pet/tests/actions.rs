use super::{START, state_at};
use crate::pet::today_ymd;

const DAILY_START: u64 = 1_700_000_000;

#[test]
fn xp_100_levels_up_and_keeps_remainder() {
    let mut pet = state_at(START);
    pet.xp = 90;
    let outcome = pet.apply_action("train", START);
    assert!(outcome.ok);
    assert!(outcome.leveled_up);
    assert_eq!(pet.level, 2);
    assert_eq!(pet.xp, 20);
    assert_eq!(outcome.animation, "train");
}

#[test]
fn cooldown_rejects_then_allows_after_duration() {
    let mut pet = state_at(5000);
    assert!(pet.apply_action("feed", 5000).ok);
    let rejected = pet.apply_action("feed", 5005);
    assert!(!rejected.ok);
    assert!(rejected.message.contains("5 more seconds"));
    assert!(pet.apply_action("feed", 5010).ok);
}

#[test]
fn each_action_has_its_own_cooldown() {
    let mut pet = state_at(5000);
    assert!(pet.apply_action("play", 5000).ok);
    assert!(!pet.apply_action("play", 5029).ok);
    assert!(pet.apply_action("pet", 5001).ok);
    assert!(!pet.apply_action("pet", 5004).ok);
    assert!(pet.apply_action("train", 5002).ok);
    assert!(!pet.apply_action("train", 5061).ok);
    assert!(pet.apply_action("train", 5062).ok);
}

#[test]
fn requirements_block_play_and_train() {
    let mut pet = state_at(START);
    pet.energy = 10;
    assert!(!pet.apply_action("play", START).ok);
    pet.energy = 9;
    assert!(!pet.apply_action("train", START).ok);
    assert_eq!(pet.cooldowns.play, 0);
}

#[test]
fn sleeping_accepts_only_wake_daily_and_focus() {
    let mut pet = state_at(DAILY_START);
    pet.sleeping = true;
    for name in ["feed", "play", "pet", "train", "sleep"] {
        assert!(!pet.apply_action(name, DAILY_START).ok, "{name}");
    }
    assert!(pet.apply_action("daily", DAILY_START).ok);
    assert!(pet.apply_action("focus_start", DAILY_START).ok);
    assert_eq!(pet.focus_until, Some(DAILY_START + 25 * 60));
    assert!(pet.apply_action("focus_stop", DAILY_START).ok);
    assert!(pet.apply_action("wake", DAILY_START).ok);
    assert!(!pet.sleeping);
}

#[test]
fn daily_reward_once_per_day() {
    let mut pet = state_at(DAILY_START);
    assert!(pet.apply_action("daily", DAILY_START).ok);
    assert_eq!(pet.coins, 10);
    assert!(!pet.apply_action("daily", DAILY_START + 60).ok);
    assert_eq!(pet.coins, 10);
    assert!(pet.apply_action("daily", DAILY_START + 86_400).ok);
    assert_eq!(pet.coins, 20);
}

#[test]
fn unknown_action_is_rejected() {
    let mut pet = state_at(START);
    assert!(!pet.apply_action("dance", START).ok);
}

#[test]
fn civil_date_matches_known_timestamp() {
    assert_eq!(today_ymd(DAILY_START), "2023-11-15");
    assert_eq!(today_ymd(0), "1970-01-01");
}
