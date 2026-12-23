use super::START;
use crate::pet::PetState;

#[test]
fn corrupt_json_recovers_safely() {
    let pet = PetState::parse_and_validate("{not valid json!!");
    assert_eq!(pet, PetState::default());
    assert_eq!(pet.name, "AISemut");
    assert_eq!(pet.level, 1);
    assert_eq!(pet.fullness, 65);
}

#[test]
fn wrong_shape_json_recovers_safely() {
    assert_eq!(PetState::parse_and_validate("[1,2,3]"), PetState::default());
    assert_eq!(PetState::parse_and_validate(""), PetState::default());
}

#[test]
fn sanitize_clamps_out_of_range_values() {
    let raw = r#"{"name":"   ","fullness":500,"energy":-4,"xp":250,"level":0,"carrySecs":1300}"#;
    let pet = PetState::parse_and_validate(raw);
    assert_eq!(pet.name, "AISemut");
    assert_eq!(pet.fullness, 100);
    assert_eq!(pet.energy, 0);
    assert_eq!(pet.level, 3);
    assert_eq!(pet.xp, 50);
    assert_eq!(pet.carry_secs, 100);
}

#[test]
fn save_and_load_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pet.json");
    let pet = PetState {
        last_updated_at: Some(START),
        coins: 7,
        ..PetState::default()
    };
    pet.save(&path).unwrap();
    let loaded = PetState::load(&path, START);
    assert_eq!(loaded.coins, 7);
    assert_eq!(loaded.last_updated_at, Some(START));
}

#[test]
fn load_missing_or_broken_file_gives_default_stamped_now() {
    let dir = tempfile::tempdir().unwrap();
    let missing = PetState::load(&dir.path().join("none.json"), START);
    assert_eq!(missing.last_updated_at, Some(START));
    let broken_path = dir.path().join("broken.json");
    std::fs::write(&broken_path, "{{{").unwrap();
    let broken = PetState::load(&broken_path, START);
    assert_eq!(broken.fullness, 65);
    assert_eq!(broken.last_updated_at, Some(START));
}
