use agentic_core::settings::AgentSettings;

#[test]
fn voice_narration_is_off_by_default() {
    assert!(!AgentSettings::default().agent_voice_narration);
}

#[test]
fn missing_field_deserializes_to_off() {
    let settings: AgentSettings = serde_json::from_str("{}").unwrap();
    assert!(!settings.agent_voice_narration);
}

#[test]
fn narration_flag_round_trips() {
    let settings: AgentSettings =
        serde_json::from_str(r#"{"agent_voice_narration":true}"#).unwrap();
    assert!(settings.agent_voice_narration);
}
