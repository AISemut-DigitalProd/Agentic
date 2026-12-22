#[path = "support/curator_fixture.rs"]
mod curator_fixture;
#[path = "support/fake_clock.rs"]
mod fake_clock;

use std::sync::Arc;

use agentic_core::curator::IdleTracker;
use agentic_core::write_approval::SkillAuthor;

use curator_fixture::{DAY, START, curator, library, write_authored};
use fake_clock::FakeClock;

const INTERVAL_DAYS: u64 = 7;
const LONG_IDLE_SECS: u64 = 3 * 3600;
const SHORT_IDLE_SECS: u64 = 60;

#[test]
fn first_sighting_only_seeds_the_schedule() {
    let (_dir, lib) = library();
    write_authored(&lib, "skill", SkillAuthor::AgentMade);
    let clock = FakeClock::at(START, 0);
    let curator = curator(&lib, &clock);

    assert!(curator.maybe_run(LONG_IDLE_SECS).is_none());
    assert_eq!(curator.state().last_run_at, START);
    assert_eq!(curator.state().run_count, 0);
}

#[test]
fn runs_only_after_interval_and_enough_idle_time() {
    let (_dir, lib) = library();
    write_authored(&lib, "skill", SkillAuthor::AgentMade);
    let clock = FakeClock::at(START, 0);
    let curator = curator(&lib, &clock);
    curator.maybe_run(LONG_IDLE_SECS);

    clock.set(START + DAY);
    assert!(curator.maybe_run(LONG_IDLE_SECS).is_none());

    clock.set(START + INTERVAL_DAYS * DAY);
    assert!(curator.maybe_run(SHORT_IDLE_SECS).is_none());
    assert!(curator.maybe_run(LONG_IDLE_SECS).is_some());
    assert_eq!(curator.state().run_count, 1);
    assert!(curator.maybe_run(LONG_IDLE_SECS).is_none());
}

#[test]
fn paused_curator_never_runs() {
    let (_dir, lib) = library();
    let clock = FakeClock::at(START, 0);
    let curator = curator(&lib, &clock);
    curator.maybe_run(LONG_IDLE_SECS);
    curator.set_paused(true);

    clock.set(START + INTERVAL_DAYS * DAY);
    assert!(curator.maybe_run(LONG_IDLE_SECS).is_none());
}

#[test]
fn idle_tracker_follows_the_clock_and_resets_on_touch() {
    let clock = FakeClock::at(START, 0);
    let tracker = IdleTracker::new(Arc::new(clock.clone()));

    clock.set(START + LONG_IDLE_SECS);
    assert_eq!(tracker.idle_secs(), LONG_IDLE_SECS);

    tracker.touch();
    assert_eq!(tracker.idle_secs(), 0);
}

#[test]
fn tick_uses_the_tracker_idle_time() {
    let (_dir, lib) = library();
    let clock = FakeClock::at(START, 0);
    let curator = curator(&lib, &clock);
    let tracker = IdleTracker::new(Arc::new(clock.clone()));
    curator.tick(&tracker);

    clock.set(START + INTERVAL_DAYS * DAY);
    tracker.touch();
    assert!(curator.tick(&tracker).is_none());
}
