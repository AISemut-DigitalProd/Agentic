use agentic_core::llm::ModelSpec;
use agentic_core::settings::{ModelEntryForm, probe_model};

const OPENROUTER_URL: &str = "https://openrouter.ai/api/v1";
const ZAI_URL: &str = "https://api.z.ai/api/paas/v4";
const STORED_KEY: &str = "kb-stored-secret";
const TYPED_KEY: &str = "kb-typed-secret";

fn stored() -> ModelSpec {
    ModelSpec {
        label: "OpenRouter".into(),
        base_url: OPENROUTER_URL.into(),
        model: "openrouter/free".into(),
        api_key: STORED_KEY.into(),
        ..ModelSpec::default()
    }
}

fn form(base_url: &str, api_key: &str) -> ModelEntryForm {
    ModelEntryForm {
        label: "Z.ai (GLM)".into(),
        base_url: base_url.into(),
        model: "glm-4.7-flash".into(),
        api_key: api_key.into(),
        ..ModelEntryForm::default()
    }
}

#[test]
fn stored_key_is_kept_for_the_same_endpoint() {
    let model = probe_model(&form(&format!("{OPENROUTER_URL}/"), ""), &stored());
    assert_eq!(model.api_key, STORED_KEY);
}

#[test]
fn stored_key_is_not_sent_to_a_new_provider() {
    let model = probe_model(&form(ZAI_URL, ""), &stored());
    assert!(model.api_key.is_empty());
    assert_eq!(model.base_url, ZAI_URL);
}

#[test]
fn typed_key_is_used_for_a_new_provider() {
    let model = probe_model(&form(ZAI_URL, TYPED_KEY), &stored());
    assert_eq!(model.api_key, TYPED_KEY);
}

#[test]
fn first_setup_keeps_the_stored_key() {
    let first = ModelSpec {
        base_url: String::new(),
        ..stored()
    };
    let model = probe_model(&form(ZAI_URL, ""), &first);
    assert_eq!(model.api_key, STORED_KEY);
}

#[test]
fn blank_display_name_falls_back_to_the_model_id() {
    let entry = ModelEntryForm {
        label: "  ".into(),
        ..form(ZAI_URL, TYPED_KEY)
    };
    assert_eq!(probe_model(&entry, &stored()).label, "glm-4.7-flash");
}
