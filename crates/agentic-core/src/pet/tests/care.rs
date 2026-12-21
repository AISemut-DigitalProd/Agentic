use super::super::PetState;
use super::super::care::{BORED_HAPPINESS_MAX, CareNeed, HUNGRY_FULLNESS_MAX, care_need};

fn calm_state() -> PetState {
    PetState {
        fullness: HUNGRY_FULLNESS_MAX + 1,
        happiness: BORED_HAPPINESS_MAX + 1,
        ..PetState::default()
    }
}

#[test]
fn calm_pet_needs_nothing() {
    assert_eq!(care_need(&calm_state()), None);
}

#[test]
fn hungry_at_fullness_boundary() {
    let at_limit = PetState {
        fullness: HUNGRY_FULLNESS_MAX,
        ..calm_state()
    };
    assert_eq!(care_need(&at_limit), Some(CareNeed::Hungry));
    let above_limit = PetState {
        fullness: HUNGRY_FULLNESS_MAX + 1,
        ..calm_state()
    };
    assert_eq!(care_need(&above_limit), None);
}

#[test]
fn wants_play_at_happiness_boundary() {
    let at_limit = PetState {
        happiness: BORED_HAPPINESS_MAX,
        ..calm_state()
    };
    assert_eq!(care_need(&at_limit), Some(CareNeed::Play));
    let above_limit = PetState {
        happiness: BORED_HAPPINESS_MAX + 1,
        ..calm_state()
    };
    assert_eq!(care_need(&above_limit), None);
}

#[test]
fn hungry_wins_over_play() {
    let both = PetState {
        fullness: HUNGRY_FULLNESS_MAX,
        happiness: BORED_HAPPINESS_MAX,
        ..calm_state()
    };
    assert_eq!(care_need(&both), Some(CareNeed::Hungry));
}

#[test]
fn serializes_lowercase() {
    assert_eq!(
        serde_json::to_string(&CareNeed::Hungry).unwrap(),
        "\"hungry\""
    );
    assert_eq!(serde_json::to_string(&CareNeed::Play).unwrap(), "\"play\"");
}
