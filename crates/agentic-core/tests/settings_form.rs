use agentic_core::memory::EMBED_SECRET_KEY;
use agentic_core::settings::{
    AgentSettings, AppPaths, Secrets, SettingsForm, apply_form, load_secrets, load_settings,
    save_secrets, save_settings, settings_view,
};

#[path = "support/settings_fixture.rs"]
mod settings_fixture;

use settings_fixture::{
    EMBED_KEY, NEW_KEY, NEW_LABEL, NEW_SECRET_NAME, OLD_KEY, OLD_SECRET_NAME, form, stored_secrets,
};

#[test]
fn form_fills_main_model_and_agent_fields() {
    let mut settings = AgentSettings::default();
    let mut secrets = Secrets::default();
    apply_form(&form(), &mut settings, &mut secrets).unwrap();
    let main = &settings.models[0];
    assert_eq!(main.label, NEW_LABEL);
    assert_eq!(main.base_url, "http://127.0.0.1:8080/v1");
    assert_eq!(main.model, "qwen");
    assert_eq!(settings.python_mode, "docker");
    assert!(settings.agent_auto_allow);
}

#[test]
fn blank_key_keeps_stored_key_under_new_label() {
    let mut settings = AgentSettings::default();
    let mut secrets = stored_secrets();
    apply_form(&form(), &mut settings, &mut secrets).unwrap();
    assert_eq!(settings.models[0].api_key, OLD_KEY);
    assert_eq!(secrets.get(OLD_SECRET_NAME), None);
}

#[test]
fn typed_key_replaces_stored_key() {
    let mut settings = AgentSettings::default();
    let mut secrets = stored_secrets();
    let typed = SettingsForm {
        api_key: NEW_KEY.into(),
        ..form()
    };
    apply_form(&typed, &mut settings, &mut secrets).unwrap();
    assert_eq!(settings.models[0].api_key, NEW_KEY);
}

#[test]
fn env_filled_key_is_not_persisted() {
    let mut settings = AgentSettings::default();
    settings.models[0].api_key = "from-env".into();
    let mut secrets = Secrets::default();
    apply_form(&form(), &mut settings, &mut secrets).unwrap();
    assert!(settings.models[0].api_key.is_empty());
}

#[test]
fn embeddings_key_goes_to_secrets_only_when_typed() {
    let mut settings = AgentSettings::default();
    let mut secrets = Secrets::from([(EMBED_SECRET_KEY.to_string(), EMBED_KEY.to_string())]);
    let with_embed = SettingsForm {
        embed_base: "https://embed.example/v1".into(),
        embed_model: "bge".into(),
        ..form()
    };
    apply_form(&with_embed, &mut settings, &mut secrets).unwrap();
    assert_eq!(secrets.get(EMBED_SECRET_KEY), Some(EMBED_KEY));
    let typed = SettingsForm {
        embed_api_key: NEW_KEY.into(),
        ..with_embed
    };
    apply_form(&typed, &mut settings, &mut secrets).unwrap();
    assert_eq!(secrets.get(EMBED_SECRET_KEY), Some(NEW_KEY));
    assert_eq!(settings.embed_model, "bge");
}

#[test]
fn view_reports_saved_keys_without_values() {
    let settings = AgentSettings::default();
    let secrets = Secrets::from([
        (OLD_SECRET_NAME.to_string(), OLD_KEY.to_string()),
        (EMBED_SECRET_KEY.to_string(), EMBED_KEY.to_string()),
    ]);
    let view = settings_view(&settings, &secrets);
    assert!(view.api_key_saved);
    assert!(view.embed_api_key_saved);
    let json = serde_json::to_string(&view).unwrap();
    assert!(!json.contains(OLD_KEY));
    assert!(!json.contains(EMBED_KEY));
}

#[test]
fn view_maps_legacy_local_mode_to_bwrap() {
    let settings = AgentSettings {
        python_mode: "local".into(),
        ..AgentSettings::default()
    };
    let view = settings_view(&settings, &Secrets::default());
    assert_eq!(view.sandbox_mode, "bwrap");
    assert!(!view.api_key_saved);
}

#[test]
fn form_debug_redacts_keys() {
    let typed = SettingsForm {
        api_key: NEW_KEY.into(),
        embed_api_key: EMBED_KEY.into(),
        ..form()
    };
    let printed = format!("{typed:?}");
    assert!(!printed.contains(NEW_KEY));
    assert!(!printed.contains(EMBED_KEY));
}

#[test]
fn saved_form_round_trips_through_store() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path());
    save_secrets(&paths, &stored_secrets()).unwrap();
    let mut settings = load_settings(&paths);
    let mut secrets = load_secrets(&paths);
    apply_form(&form(), &mut settings, &mut secrets).unwrap();
    save_secrets(&paths, &secrets).unwrap();
    save_settings(&paths, &settings).unwrap();
    let reloaded = load_secrets(&paths);
    assert_eq!(reloaded.get(NEW_SECRET_NAME), Some(OLD_KEY));
    assert_eq!(reloaded.get(OLD_SECRET_NAME), None);
    assert_eq!(load_settings(&paths).models[0].api_key, OLD_KEY);
    let plain = std::fs::read_to_string(paths.settings_file()).unwrap();
    assert!(!plain.contains(OLD_KEY));
}
