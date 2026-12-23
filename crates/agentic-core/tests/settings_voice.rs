use agentic_core::settings::{
    AgentSettings, Secrets, SettingsForm, WHISPER_MODEL_ERROR, apply_form, settings_view,
    validate_form,
};
use serde_json::json;

#[path = "support/settings_fixture.rs"]
mod settings_fixture;

use settings_fixture::form;

fn typed(extra: serde_json::Value) -> SettingsForm {
    let mut base = json!({
        "label": "Lokal",
        "baseUrl": "http://127.0.0.1:8080/v1",
        "sandboxMode": "auto"
    });
    base.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    serde_json::from_value(base).unwrap()
}

#[test]
fn defaults_have_no_model_and_no_narration() {
    let settings = AgentSettings::default();
    assert_eq!(settings.whisper_model, "");
    assert!(!settings.agent_voice_narration);
}

#[test]
fn voice_fields_round_trip_through_form_and_view() {
    let model = tempfile::NamedTempFile::new().unwrap();
    let path = model.path().display().to_string();
    let form = typed(json!({"whisperModel": format!("  {path} "), "voiceNarration": true}));
    let mut settings = AgentSettings::default();
    apply_form(&form, &mut settings, &mut Secrets::default()).unwrap();
    assert_eq!(settings.whisper_model, path);
    assert!(settings.agent_voice_narration);
    let view = serde_json::to_value(settings_view(&settings, &Secrets::default())).unwrap();
    assert_eq!(view["whisperModel"], path);
    assert_eq!(view["voiceNarration"], true);
}

#[test]
fn old_settings_files_get_empty_voice_defaults() {
    let settings: AgentSettings =
        serde_json::from_value(json!({"agent_auto_allow": true})).unwrap();
    assert_eq!(settings.whisper_model, "");
}

#[test]
fn a_missing_model_file_is_rejected_and_blank_is_allowed() {
    let missing = typed(json!({"whisperModel": "/nonexistent/ggml-base.bin"}));
    assert_eq!(validate_form(&missing), Err(WHISPER_MODEL_ERROR));
    let mut settings = AgentSettings::default();
    assert!(apply_form(&missing, &mut settings, &mut Secrets::default()).is_err());
    assert_eq!(settings.whisper_model, "");
    assert_eq!(validate_form(&form()), Ok(()));
}

#[test]
fn turning_narration_off_clears_the_stored_value() {
    let mut settings = AgentSettings {
        agent_voice_narration: true,
        ..AgentSettings::default()
    };
    apply_form(&form(), &mut settings, &mut Secrets::default()).unwrap();
    assert!(!settings.agent_voice_narration);
}
