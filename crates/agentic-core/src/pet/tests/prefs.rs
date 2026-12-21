use crate::pet::PetPrefs;
use crate::pet::placement::{DEFAULT_HOME_X, DEFAULT_HOME_Y};

#[test]
fn garbage_input_falls_back_to_defaults() {
    assert_eq!(PetPrefs::parse("not json"), PetPrefs::default());
}

#[test]
fn partial_input_keeps_defaults_for_missing_keys() {
    let prefs = PetPrefs::parse(r#"{"mini":true}"#);
    assert!(prefs.mini);
    assert!(prefs.roam);
    assert_eq!(prefs.home.x, DEFAULT_HOME_X);
    assert_eq!(prefs.home.y, DEFAULT_HOME_Y);
}

#[test]
fn out_of_range_home_is_sanitized() {
    let prefs = PetPrefs::parse(r#"{"home":{"x":4.0,"y":-2.0}}"#);
    assert_eq!(prefs.home.x, 1.0);
    assert_eq!(prefs.home.y, 0.0);
}

#[test]
fn set_flag_updates_known_keys_only() {
    let mut prefs = PetPrefs::default();
    assert!(prefs.set_flag("sound", false));
    assert!(!prefs.sound);
    assert!(!prefs.set_flag("unknown", true));
}

#[test]
fn save_and_load_round_trip() {
    let dir = std::env::temp_dir().join(format!("pet-prefs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("pet-prefs.json");
    let mut prefs = PetPrefs::default();
    prefs.set_flag("hidden", true);
    prefs.save(&path).unwrap();
    assert_eq!(PetPrefs::load(&path), prefs);
    std::fs::remove_dir_all(&dir).unwrap();
}
