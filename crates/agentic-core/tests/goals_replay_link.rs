use agentic_core::goals::{
    EvidenceLink, GoalStore, UNKNOWN_REPLAY_RUN_ERROR, UNKNOWN_REPLAY_STEP_ERROR,
};
use agentic_core::replay::{ReplayStore, StepInput, Thumbnailer};
use tempfile::tempdir;

const NOW: u64 = 1_000;
const RUN: &str = "run-1";
const MISSING_RUN: &str = "run-missing";
const MISSING_STEP: u32 = 99;

struct NoThumbnails;

impl Thumbnailer for NoThumbnails {
    fn jpeg_thumbnail(&self, _image: &[u8], _max_width: u32) -> Option<Vec<u8>> {
        None
    }
}

struct Fixture {
    _dir: tempfile::TempDir,
    store: GoalStore,
    replay: ReplayStore,
    goal_id: String,
    card_id: String,
    step: u32,
}

fn fixture() -> Fixture {
    let dir = tempdir().unwrap();
    let store = GoalStore::new(dir.path().join("goals.json"));
    let replay = ReplayStore::at(dir.path().join("replay"));
    let step = replay
        .record(
            RUN,
            StepInput {
                at: NOW,
                ..StepInput::default()
            },
            &NoThumbnails,
        )
        .unwrap();
    let goal = store.create_goal("Goal", "", NOW).unwrap();
    let card_id = store.add_card(&goal.id, "Card", "", NOW).unwrap().id;
    Fixture {
        _dir: dir,
        store,
        replay,
        goal_id: goal.id,
        card_id,
        step,
    }
}

fn link(run_id: &str, step: Option<u32>) -> EvidenceLink {
    EvidenceLink {
        run_id: run_id.to_string(),
        step,
    }
}

#[test]
fn unknown_run_is_rejected() {
    let fx = fixture();
    let error = fx
        .store
        .link_replay_evidence(
            &fx.goal_id,
            &fx.card_id,
            link(MISSING_RUN, None),
            &fx.replay,
            NOW,
        )
        .unwrap_err();
    assert_eq!(error, UNKNOWN_REPLAY_RUN_ERROR);
}

#[test]
fn unknown_step_is_rejected() {
    let fx = fixture();
    let error = fx
        .store
        .link_replay_evidence(
            &fx.goal_id,
            &fx.card_id,
            link(RUN, Some(MISSING_STEP)),
            &fx.replay,
            NOW,
        )
        .unwrap_err();
    assert_eq!(error, UNKNOWN_REPLAY_STEP_ERROR);
}

#[test]
fn valid_run_and_step_link_to_the_card() {
    let fx = fixture();
    let goal = fx
        .store
        .link_replay_evidence(
            &fx.goal_id,
            &fx.card_id,
            link(RUN, Some(fx.step)),
            &fx.replay,
            NOW,
        )
        .unwrap();
    assert_eq!(goal.cards[0].evidence.len(), 1);
    assert_eq!(goal.cards[0].evidence[0].run_id, RUN);
}

#[test]
fn run_only_link_is_accepted() {
    let fx = fixture();
    let goal = fx
        .store
        .link_replay_evidence(&fx.goal_id, &fx.card_id, link(RUN, None), &fx.replay, NOW)
        .unwrap();
    assert_eq!(goal.cards[0].evidence[0].step, None);
}
