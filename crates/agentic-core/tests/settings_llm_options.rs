use agentic_core::llm::MixtureConfig;
use agentic_core::settings::{
    AgentSettings, AppPaths, Secrets, SettingsForm, add_extra_keys, apply_form, load_secrets,
    load_settings, save_secrets, save_settings, saving_policy, settings_view,
};
use serde_json::json;

#[path = "support/settings_fixture.rs"]
mod settings_fixture;
use settings_fixture::{NEW_LABEL, form};

fn typed_form() -> SettingsForm {
    serde_json::from_value(json!({
        "baseUrl": "http://127.0.0.1:8080/v1",
        "sandboxMode": "auto",
        "savingMode": true,
        "savingLocalModel": " Ollama ",
        "savingCheapModel": "Mini",
        "mixture": {"enabled": true, "proposers": ["A", "B"], "aggregator": "A"}
    }))
    .unwrap()
}

#[test]
fn saving_is_off_by_default_and_old_files_load() {
    let settings = AgentSettings::default();
    assert!(!settings.agent_saving_mode);
    assert!(settings.agent_key_pool.0.is_empty());
    assert!(!saving_policy(&settings).enabled);
    let old: AgentSettings = serde_json::from_value(json!({"agent_auto_allow": true})).unwrap();
    assert!(!old.agent_saving_mode);
}

#[test]
fn form_round_trips_saving_and_mixture_into_settings_and_view() {
    let mut settings = AgentSettings::default();
    apply_form(&typed_form(), &mut settings, &mut Secrets::default()).unwrap();
    assert!(settings.agent_saving_mode);
    assert_eq!(settings.agent_saving_local_model, "Ollama");
    assert_eq!(settings.agent_saving_cheap_model, "Mini");
    assert!(settings.agent_mixture.enabled);
    let view = serde_json::to_value(settings_view(&settings, &Secrets::default())).unwrap();
    assert_eq!(view["savingMode"], json!(true));
    assert_eq!(view["savingLocalModel"], json!("Ollama"));
    assert_eq!(view["mixture"]["proposers"], json!(["A", "B"]));
    let policy = saving_policy(&settings);
    assert!(policy.enabled);
    assert_eq!(policy.cheap_model_label, "Mini");
}

#[test]
fn form_without_llm_fields_leaves_existing_values_untouched() {
    let mut settings = AgentSettings {
        agent_saving_mode: true,
        agent_mixture: MixtureConfig {
            enabled: true,
            ..MixtureConfig::default()
        },
        ..AgentSettings::default()
    };
    apply_form(&form(), &mut settings, &mut Secrets::default()).unwrap();
    assert!(settings.agent_saving_mode);
    assert!(settings.agent_mixture.enabled);
}

#[test]
fn renaming_the_main_model_moves_its_extra_key_pool() {
    let mut settings = AgentSettings::default();
    let mut secrets = Secrets::default();
    let old_label = settings.models[0].display_label().to_string();
    add_extra_keys(&mut settings, &mut secrets, &old_label, &["extra".into()]);
    apply_form(&form(), &mut settings, &mut secrets).unwrap();
    assert!(settings.agent_key_pool.0.contains_key(NEW_LABEL));
    assert!(!settings.agent_key_pool.0.contains_key(&old_label));
}

#[test]
fn extra_keys_live_in_the_vault_and_pool_survives_reload() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path());
    let mut settings = load_settings(&paths);
    let mut secrets = load_secrets(&paths);
    let label = settings.models[0].display_label().to_string();
    add_extra_keys(
        &mut settings,
        &mut secrets,
        &label,
        &["sk-extra-secret".into()],
    );
    save_secrets(&paths, &secrets).unwrap();
    save_settings(&paths, &settings).unwrap();
    let reloaded = load_settings(&paths);
    let references = reloaded.agent_key_pool.0.get(&label).unwrap();
    assert_eq!(
        load_secrets(&paths).get(&references[0]),
        Some("sk-extra-secret")
    );
    let plain = std::fs::read_to_string(paths.settings_file()).unwrap();
    assert!(!plain.contains("sk-extra-secret"));
}
