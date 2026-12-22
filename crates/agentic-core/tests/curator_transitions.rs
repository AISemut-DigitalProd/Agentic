#[path = "support/curator_fixture.rs"]
mod curator_fixture;
#[path = "support/fake_clock.rs"]
mod fake_clock;

use agentic_core::curator::{ARCHIVE_DIR, SkillState, USAGE_FILE};
use agentic_core::write_approval::SkillAuthor;

use curator_fixture::{DAY, START, curator, library, write_authored};
use fake_clock::FakeClock;

const STALE_DAYS: u64 = 15;
const ARCHIVE_DAYS: u64 = 31;
const PINNED_NAME: &str = "pinned";
const AGENT_NAME: &str = "agent-skill";
const USER_NAME: &str = "user-skill";

#[test]
fn unseen_skill_is_seeded_then_marked_stale_then_archived() {
    let (_dir, lib) = library();
    write_authored(&lib, AGENT_NAME, SkillAuthor::AgentMade);
    let clock = FakeClock::at(START, 0);
    let curator = curator(&lib, &clock);

    assert_eq!(curator.run_now().seeded, 1);

    clock.set(START + STALE_DAYS * DAY);
    assert_eq!(curator.run_now().marked_stale, 1);
    assert_eq!(curator.usage().load()[AGENT_NAME].state, SkillState::Stale);

    clock.set(START + ARCHIVE_DAYS * DAY);
    assert_eq!(curator.run_now().archived, 1);
    assert!(!lib.dir().join(format!("{AGENT_NAME}.md")).exists());
    assert!(
        lib.dir()
            .join(ARCHIVE_DIR)
            .join(format!("{AGENT_NAME}.md"))
            .exists()
    );
}

#[test]
fn recent_use_reactivates_a_stale_skill() {
    let (_dir, lib) = library();
    write_authored(&lib, AGENT_NAME, SkillAuthor::AgentMade);
    let clock = FakeClock::at(START, 0);
    let curator = curator(&lib, &clock);
    curator.run_now();
    clock.set(START + STALE_DAYS * DAY);
    curator.run_now();

    curator
        .usage()
        .record_use(AGENT_NAME, START + STALE_DAYS * DAY);
    assert_eq!(curator.run_now().reactivated, 1);
    assert_eq!(curator.usage().load()[AGENT_NAME].state, SkillState::Active);
}

#[test]
fn pinned_skills_are_never_touched() {
    let (_dir, lib) = library();
    write_authored(&lib, PINNED_NAME, SkillAuthor::AgentMade);
    let clock = FakeClock::at(START, 0);
    let curator = curator(&lib, &clock);
    curator.run_now();
    curator.usage().set_pinned(PINNED_NAME, true, START);

    clock.set(START + ARCHIVE_DAYS * DAY);
    let counts = curator.run_now();

    assert_eq!(counts.archived, 0);
    assert!(lib.dir().join(format!("{PINNED_NAME}.md")).exists());
}

#[test]
fn user_requested_skills_are_ignored() {
    let (_dir, lib) = library();
    write_authored(&lib, USER_NAME, SkillAuthor::UserRequested);
    let clock = FakeClock::at(START, 0);
    let curator = curator(&lib, &clock);
    curator.run_now();

    clock.set(START + ARCHIVE_DAYS * DAY);
    let counts = curator.run_now();

    assert_eq!(counts.checked, 0);
    assert!(lib.dir().join(format!("{USER_NAME}.md")).exists());
    assert!(curator.usage().load().is_empty());
}

#[test]
fn usage_is_stored_in_the_sidecar_file() {
    let (_dir, lib) = library();
    write_authored(&lib, AGENT_NAME, SkillAuthor::AgentMade);
    let clock = FakeClock::at(START, 0);
    let curator = curator(&lib, &clock);

    curator.usage().record_use(AGENT_NAME, START);

    assert!(lib.dir().join(USAGE_FILE).exists());
    assert_eq!(curator.usage().load()[AGENT_NAME].use_count, 1);
}
