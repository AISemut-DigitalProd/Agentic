use super::*;
use crate::prompt::model_guide::{COMPACT_GUIDE, FULL_GUIDE, model_guide};

#[test]
fn free_and_small_models_get_compact_guide() {
    for id in [
        "meta-llama/llama-3.3-70b-instruct:free",
        "gpt-4o-mini",
        "gemini-2.0-flash-lite",
        "qwen2.5-7b-instruct",
    ] {
        assert_eq!(model_guide(id), COMPACT_GUIDE, "{id}");
    }
}

#[test]
fn strong_and_unknown_models_get_full_guide() {
    for id in ["claude-sonnet-5-5", "gpt-5", "gemini-2.5-pro", ""] {
        assert_eq!(model_guide(id), FULL_GUIDE, "{id}");
    }
}

#[test]
fn model_prompt_ends_with_its_guide() {
    let prompt = base_prompt_for_model("foo:free");
    assert!(prompt.starts_with(SYSTEM_PROMPT));
    assert!(prompt.ends_with(COMPACT_GUIDE));
    assert!(base_prompt().ends_with(FULL_GUIDE));
}

#[test]
fn system_prompt_keeps_follow_through_and_steering_rules() {
    for needle in [
        "read your draft reply",
        "# Steering",
        "does not replace it",
        "covers only that action",
    ] {
        assert!(SYSTEM_PROMPT.contains(needle), "{needle}");
    }
}

fn spec(model: &str, base_url: &str) -> ModelSpec {
    ModelSpec {
        label: model.to_string(),
        base_url: base_url.to_string(),
        model: model.to_string(),
        ..ModelSpec::default()
    }
}

#[test]
fn primary_configured_model_picks_the_guide() {
    let url = "https://example.test/v1";
    let models = [spec("gpt-5", ""), spec("gemini-2.0-flash-lite", url)];
    assert!(base_prompt_for_models(&models).ends_with(COMPACT_GUIDE));
    let strong = [spec("gpt-5", url), spec("x:free", url)];
    assert!(base_prompt_for_models(&strong).ends_with(FULL_GUIDE));
    assert!(base_prompt_for_models(&[]).ends_with(FULL_GUIDE));
}
