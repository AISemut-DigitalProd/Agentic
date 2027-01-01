use agentic_core::llm::ModelSpec;
use agentic_core::settings::{
    AgentSettings, ModelEntryForm, RoutingForm, Secrets, SettingsForm, apply_form,
    apply_model_effort, extract_model_effort, secret_key_for, settings_view,
};

#[test]
fn multi_model_save_preserves_order_keys_efforts_and_round_robin() {
    let mut settings = AgentSettings::default();
    settings.models = vec![ModelSpec {
        label: "9Router: m1".into(),
        base_url: "https://9router.yanto.top/v1".into(),
        model: "m1".into(),
        tags: "coding,effort=high".into(),
        ..ModelSpec::default()
    }];
    let mut secrets = Secrets::default();
    secrets.set(secret_key_for(&settings.models[0]), "sk-saved-1".into());
    let form = SettingsForm {
        base_url: "https://9router.yanto.top/v1".into(),
        sandbox_mode: "auto".into(),
        routing: RoutingForm {
            switch_mode: Some("round_robin".into()),
            reasoning_effort: Some("high".into()),
            context_compress: Some(true),
            models: Some(vec![
                ModelEntryForm {
                    label: "9Router: m1".into(),
                    base_url: "https://9router.yanto.top/v1".into(),
                    model: "m1".into(),
                    vision: false,
                    effort: "max".into(),
                    ..ModelEntryForm::default()
                },
                ModelEntryForm {
                    label: "9Router: m2".into(),
                    base_url: "https://9router.yanto.top/v1".into(),
                    model: "m2".into(),
                    vision: true,
                    effort: "low".into(),
                    ..ModelEntryForm::default()
                },
            ]),
        },
        ..SettingsForm::default()
    };
    apply_form(&form, &mut settings, &mut secrets).unwrap();
    assert_eq!(settings.ai_switch_mode, "round_robin");
    assert_eq!(settings.agent_reasoning_effort, "high");
    assert!(settings.agent_context_compress);
    assert_eq!(settings.models.len(), 2);
    assert_eq!(settings.models[0].api_key, "sk-saved-1");
    assert_eq!(settings.models[1].api_key, "sk-saved-1");
    assert_eq!(settings.models[0].tags, "coding,effort=max");
    assert_eq!(settings.models[1].tags, "effort=low");
    assert!(settings.models[1].vision);

    let view = settings_view(&settings, &secrets);
    assert_eq!(view.routing.switch_mode, "round_robin");
    assert_eq!(view.routing.reasoning_effort, "high");
    assert_eq!(view.routing.models.len(), 2);
    assert_eq!(view.routing.models[0].effort, "max");
    assert_eq!(view.routing.models[1].effort, "low");
}

#[test]
fn model_effort_tag_round_trips_without_dropping_other_tags() {
    assert_eq!(apply_model_effort("coding,effort=low", "max"), "coding,effort=max");
    assert_eq!(apply_model_effort("coding,effort=low", "noeffort"), "coding,noeffort");
    assert_eq!(apply_model_effort("coding,effort=low", ""), "coding");
    assert_eq!(extract_model_effort("coding,effort=medium"), "medium");
    assert_eq!(extract_model_effort("coding,noeffort"), "noeffort");
}
