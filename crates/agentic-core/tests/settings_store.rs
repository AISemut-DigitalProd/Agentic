use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use agentic_core::settings::{
    AgentSettings, AppPaths, Secrets, fill_missing_keys, load_settings, normalize_pointer_mode,
    save_settings,
};

const SECRET: &str = "kb-q4-secret";
const MODEL_KEY: &str = "model:Model utama";

fn set_mode(path: &Path, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

fn mode_of(path: &Path) -> u32 {
    std::fs::metadata(path).unwrap().permissions().mode()
}

#[test]
fn save_keeps_key_out_of_settings_json() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path());
    let mut s = AgentSettings::default();
    s.models[0].api_key = SECRET.into();
    save_settings(&paths, &s).unwrap();
    let plain = std::fs::read_to_string(paths.settings_file()).unwrap();
    assert!(!plain.contains(SECRET));
    assert_eq!(load_settings(&paths).models[0].api_key, SECRET);
}

#[test]
fn secrets_file_is_0600_even_if_loosened() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path());
    save_settings(&paths, &AgentSettings::default()).unwrap();
    set_mode(&paths.secrets_file(), 0o644);
    save_settings(&paths, &AgentSettings::default()).unwrap();
    assert_eq!(mode_of(&paths.secrets_file()) & 0o777, 0o600);
}

#[test]
fn corrupt_files_fall_back_to_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path());
    std::fs::create_dir_all(&paths.data_dir).unwrap();
    std::fs::write(paths.settings_file(), "{not json").unwrap();
    std::fs::write(paths.secrets_file(), "[]").unwrap();
    let s = load_settings(&paths);
    assert!(s.models[0].base_url.is_empty());
    assert!(s.models[0].model.is_empty());
    assert_eq!(s.agent_max_steps, 90);
    assert_eq!(s.agent_pointer_mode, "on_action");
}

#[test]
fn debug_hides_secret_values() {
    let secrets = Secrets::from([(MODEL_KEY.into(), SECRET.into())]);
    assert!(!format!("{secrets:?}").contains(SECRET));
}

#[test]
fn env_key_fills_only_empty_keys() {
    let mut s = AgentSettings::default();
    let mut other = s.models[0].clone();
    other.label = "Other".into();
    other.api_key = "kept".into();
    s.models.push(other);
    fill_missing_keys(&mut s, &Secrets::default(), Some("from-env".into()));
    assert_eq!(s.models[0].api_key, "from-env");
    assert_eq!(s.models[1].api_key, "kept");
}

#[test]
fn stored_secret_wins_over_env_key() {
    let mut s = AgentSettings::default();
    let secrets = Secrets::from([(MODEL_KEY.into(), SECRET.into())]);
    fill_missing_keys(&mut s, &secrets, Some("from-env".into()));
    assert_eq!(s.models[0].api_key, SECRET);
}

#[test]
fn pointer_mode_normalizes_known_values() {
    assert_eq!(normalize_pointer_mode(" ALWAYS "), "always");
    assert_eq!(normalize_pointer_mode("Off"), "off");
    assert_eq!(normalize_pointer_mode("on_action"), "on_action");
    assert_eq!(normalize_pointer_mode("bogus"), "on_action");
    assert_eq!(normalize_pointer_mode(""), "on_action");
}
