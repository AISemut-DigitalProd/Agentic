use agentic_core::llm::{ModelSpec, PROVIDERS, Provider, reasoning_effort};

fn provider(id: &str) -> &'static Provider {
    PROVIDERS.iter().find(|p| p.id == id).unwrap()
}

fn spec_with_model(model: &str) -> ModelSpec {
    ModelSpec {
        model: model.into(),
        ..Default::default()
    }
}

#[test]
fn providers_match_spec() {
    let ids: Vec<_> = PROVIDERS.iter().map(|p| p.id).collect();
    assert_eq!(
        ids,
        [
            "openai",
            "openrouter",
            "groq",
            "deepseek",
            "mistral",
            "xai",
            "together",
            "fireworks",
            "gemini",
            "zai",
            "ollama",
            "lmstudio",
            "custom"
        ]
    );
    assert_eq!(provider("ollama").base_url, "http://127.0.0.1:11434/v1");
    assert_eq!(provider("lmstudio").base_url, "http://127.0.0.1:1234/v1");
    assert!(!provider("ollama").needs_key);
    assert_eq!(provider("custom").label, "Custom");
}

#[test]
fn parse_line_reads_label_url_model_key_context_vision() {
    let spec =
        ModelSpec::parse_line("Qwen | http://h:8090/v1 | qwen4 | k | 262144 | vision").unwrap();
    assert_eq!(spec.label, "Qwen");
    assert_eq!(spec.api_key, "k");
    assert_eq!(spec.context_tokens, 262_144);
    assert!(spec.vision);
    assert!(ModelSpec::parse_line("a | | m").is_none());
}

#[test]
fn debug_never_prints_api_key() {
    let spec = ModelSpec {
        api_key: "kb-q4-secret".into(),
        ..Default::default()
    };
    let printed = format!("{spec:?}");
    assert!(!printed.contains("kb-q4-secret"));
    assert!(printed.contains("[REDACTED]"));
}

#[test]
fn key_trims_trailing_slash() {
    let spec = ModelSpec {
        base_url: "http://h/v1/".into(),
        model: "m".into(),
        ..Default::default()
    };
    assert_eq!(spec.key(), "http://h/v1|m");
}

#[test]
fn effective_context_follows_model_family() {
    assert_eq!(spec_with_model("gemini-2.5").effective_context(), 1_000_000);
    assert_eq!(spec_with_model("claude-x").effective_context(), 200_000);
    assert_eq!(spec_with_model("Qwen4-35B").effective_context(), 128_000);
    assert_eq!(spec_with_model("phi").effective_context(), 32_000);
    let explicit = ModelSpec {
        context_tokens: 9_000,
        ..spec_with_model("gemini")
    };
    assert_eq!(explicit.effective_context(), 9_000);
}

#[test]
fn effective_vision_follows_model_family() {
    assert!(spec_with_model("gpt-4o-mini").effective_vision());
    assert!(spec_with_model("qwen2-vl").effective_vision());
    assert!(!spec_with_model("qwen4").effective_vision());
    let flagged = ModelSpec {
        vision: true,
        ..spec_with_model("qwen4")
    };
    assert!(flagged.effective_vision());
}

#[test]
fn matches_label_falls_back_to_model() {
    assert!(spec_with_model("m1").matches_label(" m1 "));
    assert!(!spec_with_model("m1").matches_label(""));
}

#[test]
fn reasoning_effort_is_opt_in_from_tags() {
    let mk = |tags: &str| ModelSpec {
        tags: tags.into(),
        ..Default::default()
    };
    assert_eq!(reasoning_effort(&mk(""), None), None);
    assert_eq!(
        reasoning_effort(&mk("coding,effort=high"), None),
        Some("high")
    );
    assert_eq!(
        reasoning_effort(&mk("reasoning=MEDIUM"), None),
        Some("medium")
    );
    assert_eq!(reasoning_effort(&mk("effort=med"), None), Some("medium"));
    assert_eq!(reasoning_effort(&mk("effort=bogus"), None), None);
    assert_eq!(reasoning_effort(&mk(""), Some("low")), Some("low"));
}

#[test]
fn free_tier_models_are_detected() {
    assert!(spec_with_model("openrouter/free").is_free_tier());
    assert!(spec_with_model("meta-llama/llama-3.3-70b-instruct:free").is_free_tier());
    assert!(!spec_with_model("openai/gpt-4o-mini").is_free_tier());
    assert!(!spec_with_model("free-model/paid").is_free_tier());
}
