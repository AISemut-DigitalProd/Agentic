use agentic_core::gateway::telegram::{TELEGRAM_TOKEN_KEY, bot_token};
use agentic_core::settings::{
    AgentSettings, AppPaths, load_secrets, load_settings, save_secrets, save_settings,
};

const SECRET_TOKEN: &str = "123456:very-secret";

#[test]
fn gateway_is_disabled_with_no_chats_by_default() {
    let settings = AgentSettings::default();
    assert!(!settings.gateway_enabled);
    assert!(settings.gateway_allowed_chats.is_empty());
}

#[test]
fn allowlist_persists_and_token_stays_out_of_settings_file() {
    let root = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(root.path());
    let mut settings = load_settings(&paths);
    settings.gateway_enabled = true;
    settings.gateway_allowed_chats = vec![42, 7];
    save_settings(&paths, &settings).unwrap();
    let mut secrets = load_secrets(&paths);
    secrets.set(TELEGRAM_TOKEN_KEY.into(), SECRET_TOKEN.into());
    save_secrets(&paths, &secrets).unwrap();
    let reloaded = load_settings(&paths);
    assert!(reloaded.gateway_enabled);
    assert_eq!(reloaded.gateway_allowed_chats, vec![42, 7]);
    assert_eq!(
        bot_token(&load_secrets(&paths)).as_deref(),
        Some(SECRET_TOKEN)
    );
    let on_disk = std::fs::read_to_string(paths.settings_file()).unwrap();
    assert!(!on_disk.contains(SECRET_TOKEN));
}
