use agentic_core::llm::PROVIDERS;
use agentic_core::settings::{AgentSettings, Secrets, settings_view};
use serde_json::Value;

const CUSTOM_PROVIDER_ID: &str = "custom";
const LOCAL_PROVIDER_ID: &str = "ollama";
const URL_SCHEMES: [&str; 2] = ["http://", "https://"];

fn view_json() -> Value {
    let view = settings_view(&AgentSettings::default(), &Secrets::default());
    serde_json::to_value(view).expect("settings view serializes")
}

#[test]
fn the_settings_view_lists_every_provider_preset() {
    let json = view_json();
    let providers = json["providers"].as_array().expect("providers array");
    assert_eq!(providers.len(), PROVIDERS.len());
    let local = providers
        .iter()
        .find(|provider| provider["id"] == LOCAL_PROVIDER_ID)
        .expect("local provider present");
    assert_eq!(local["needsKey"], false);
    assert!(local["baseUrl"].as_str().is_some_and(|url| !url.is_empty()));
}

#[test]
fn provider_presets_have_unique_ids_and_usable_urls() {
    let mut ids: Vec<&str> = PROVIDERS.iter().map(|provider| provider.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), PROVIDERS.len());
    for provider in PROVIDERS {
        if provider.id == CUSTOM_PROVIDER_ID {
            assert!(provider.base_url.is_empty());
            continue;
        }
        assert!(
            URL_SCHEMES
                .iter()
                .any(|scheme| provider.base_url.starts_with(scheme))
        );
        assert!(!provider.base_url.ends_with('/'));
    }
}
