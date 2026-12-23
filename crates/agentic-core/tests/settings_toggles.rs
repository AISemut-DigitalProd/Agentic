use agentic_core::settings::{
    AgentSettings, SafetyToggles, Secrets, SettingsForm, apply_form, settings_view,
};
use serde_json::json;

#[path = "support/settings_fixture.rs"]
mod settings_fixture;

use settings_fixture::form;

#[test]
fn defaults_enable_only_the_malware_check() {
    let settings = AgentSettings::default();
    assert!(!settings.agent_smart_approval);
    assert!(settings.agent_mcp_osv_check);
    assert!(!settings.agent_memory_write_approval);
    assert!(!settings.agent_skill_write_approval);
    assert_eq!(
        SafetyToggles::default(),
        SafetyToggles::from_settings(&settings)
    );
}

#[test]
fn old_settings_files_get_the_new_defaults() {
    let settings: AgentSettings =
        serde_json::from_value(json!({"agent_auto_allow": true})).unwrap();
    assert!(!settings.agent_smart_approval);
    assert!(settings.agent_mcp_osv_check);
}

#[test]
fn form_without_toggles_keeps_the_defaults() {
    let parsed: SettingsForm = serde_json::from_value(json!({"baseUrl": "http://x"})).unwrap();
    assert_eq!(parsed.toggles, SafetyToggles::default());
}

#[test]
fn toggles_round_trip_through_form_and_view() {
    let typed: SettingsForm = serde_json::from_value(json!({
        "label": "Lokal",
        "baseUrl": "http://127.0.0.1:8080/v1",
        "sandboxMode": "auto",
        "smartApproval": true,
        "mcpOsvCheck": false,
        "memoryWriteApproval": true,
        "skillWriteApproval": true
    }))
    .unwrap();
    let mut settings = AgentSettings::default();
    apply_form(&typed, &mut settings, &mut Secrets::default()).unwrap();
    assert!(settings.agent_smart_approval);
    assert!(!settings.agent_mcp_osv_check);
    assert!(settings.agent_memory_write_approval);
    assert!(settings.agent_skill_write_approval);
    let view = serde_json::to_value(settings_view(&settings, &Secrets::default())).unwrap();
    assert_eq!(view["smartApproval"], true);
    assert_eq!(view["mcpOsvCheck"], false);
    assert_eq!(view["memoryWriteApproval"], true);
    assert_eq!(view["skillWriteApproval"], true);
}

#[test]
fn turning_toggles_off_clears_stored_values() {
    let mut settings = AgentSettings {
        agent_smart_approval: true,
        agent_memory_write_approval: true,
        agent_skill_write_approval: true,
        ..AgentSettings::default()
    };
    let cleared = SettingsForm {
        toggles: SafetyToggles {
            smart_approval: false,
            mcp_osv_check: true,
            memory_write_approval: false,
            skill_write_approval: false,
        },
        ..form()
    };
    apply_form(&cleared, &mut settings, &mut Secrets::default()).unwrap();
    assert!(!settings.agent_smart_approval);
    assert!(!settings.agent_memory_write_approval);
    assert!(!settings.agent_skill_write_approval);
    assert!(settings.agent_mcp_osv_check);
}
