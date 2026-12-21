use super::{START, state_at};
use crate::pet::{Mood, Stage};

const SECS_PER_HOUR: u64 = 3600;
const TICK_SECS: u64 = 600;

#[test]
fn offline_recovery_caps_at_8_hours_and_keeps_carry() {
    let mut pet = state_at(START);
    pet.fullness = 100;
    pet.energy = 100;
    pet.happiness = 100;
    pet.bond = 50;
    let day_later = START + 24 * SECS_PER_HOUR;
    assert!(pet.tick(day_later));
    assert_eq!(pet.fullness, 100 - 48 * 2);
    assert_eq!(pet.energy, 100 - 48);
    assert_eq!(pet.happiness, 100 - 48);
    assert_eq!(pet.bond, 50);

    pet.tick(day_later + TICK_SECS / 2);
    assert_eq!(pet.carry_secs, TICK_SECS / 2);
    pet.tick(day_later + TICK_SECS);
    assert_eq!(pet.carry_secs, 0);
    assert_eq!(pet.energy, 51);
}

#[test]
fn clock_going_backwards_changes_nothing() {
    let mut pet = state_at(START);
    assert!(!pet.tick(START - 1));
    assert_eq!(pet.energy, 80);
    assert_eq!(pet.last_updated_at, Some(START - 1));
}

#[test]
fn sleep_recovers_energy_and_auto_wakes_at_100() {
    let mut pet = state_at(START);
    pet.energy = 90;
    pet.fullness = 50;
    pet.sleeping = true;
    pet.tick(START + 2 * TICK_SECS);
    assert_eq!(pet.energy, 100);
    assert!(!pet.sleeping);
    assert_eq!(pet.fullness, 48);
}

#[test]
fn sleep_keeps_sleeping_below_100() {
    let mut pet = state_at(START);
    pet.energy = 50;
    pet.sleeping = true;
    pet.tick(START + TICK_SECS);
    assert_eq!(pet.energy, 55);
    assert!(pet.sleeping);
}

#[test]
fn focus_timer_completion_counts_as_change() {
    let mut pet = state_at(START);
    pet.focus_until = Some(START + 10);
    assert!(pet.tick(START + 10));
    assert_eq!(pet.focus_until, None);
}

#[test]
fn mood_follows_fixed_priority_order() {
    let mut pet = state_at(START);
    pet.sleeping = true;
    pet.energy = 10;
    assert_eq!(pet.mood(), Mood::Sleeping);
    pet.sleeping = false;
    pet.fullness = 10;
    assert_eq!(pet.mood(), Mood::Tired);
    pet.energy = 80;
    assert_eq!(pet.mood(), Mood::Angry);
    pet.fullness = 80;
    pet.happiness = 20;
    assert_eq!(pet.mood(), Mood::Sad);
    pet.happiness = 90;
    pet.energy = 30;
    assert_eq!(pet.mood(), Mood::Nervous);
    pet.energy = 80;
    pet.bond = 75;
    assert_eq!(pet.mood(), Mood::Affectionate);
    pet.bond = 10;
    assert_eq!(pet.mood(), Mood::Smiling);
    pet.happiness = 50;
    assert_eq!(pet.mood(), Mood::Idle);
}

#[test]
fn evolution_stages_follow_level() {
    let mut pet = state_at(START);
    pet.level = 1;
    assert_eq!(pet.stage(), Stage::Baby);
    pet.level = 10;
    assert_eq!(pet.stage(), Stage::Rookie);
    pet.level = 25;
    assert_eq!(pet.stage(), Stage::Champion);
}
