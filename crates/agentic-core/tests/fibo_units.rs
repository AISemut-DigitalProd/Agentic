use agentic_core::fibo::{
    FiboAccess, FiboProvider, FiboRequest, FiboResult, SCHEMA_ONLY, build_structured_prompt,
    extract_image_url, extract_structured_prompt, validate_request, wrap_fibo_output_html,
};
use serde_json::json;

fn request(prompt: &str) -> FiboRequest {
    FiboRequest::from_action(&json!({ "prompt": prompt }))
}

#[test]
fn requests_default_and_validate_their_fields() {
    let fox = request("a red fox in fresh snow");
    assert_eq!(
        (fox.mode.as_str(), fox.aspect_ratio.as_str()),
        ("generate", "16:9")
    );
    assert!(validate_request(&fox).is_ok());
    let bad = |patch: serde_json::Value| {
        let mut action = json!({"prompt": "fox"});
        action
            .as_object_mut()
            .unwrap()
            .extend(patch.as_object().unwrap().clone());
        validate_request(&FiboRequest::from_action(&action)).unwrap_err()
    };
    assert!(bad(json!({"mode": "paint"})).starts_with("mode must be one of"));
    assert!(bad(json!({"prompt": "  "})).starts_with("prompt must not be empty"));
    assert!(bad(json!({"prompt": "x".repeat(32_001)})).starts_with("prompt is too long"));
    assert!(bad(json!({"aspect_ratio": "5:4"})).starts_with("aspect_ratio must be one of"));
    assert!(bad(json!({"prompt": "a\u{0}b"})).contains("null bytes"));
    assert!(bad(json!({"structured_prompt": "text"})).contains("JSON object"));
}

#[test]
fn structured_prompts_are_built_fresh_or_refined_in_place() {
    let mut fresh = request("fox");
    fresh.seed = Some(7);
    let built = build_structured_prompt(&fresh);
    assert_eq!(built["short_description"], "fox");
    assert_eq!(built["objects"][0]["description"], "fox");
    assert_eq!(
        (built["seed"].as_u64(), built["aspect_ratio"].as_str()),
        (Some(7), Some("16:9"))
    );
    assert!(built.get("refinement_instruction").is_none());
    let refine = FiboRequest::from_action(&json!({"prompt": "warmer light", "mode": "refine"}));
    assert_eq!(
        build_structured_prompt(&refine)["refinement_instruction"],
        "warmer light"
    );
    let existing = FiboRequest::from_action(&json!({
        "prompt": "add snow", "aspect_ratio": "1:1",
        "structured_prompt": {"short_description": "", "lighting": {"conditions": "dusk"}, "aspect_ratio": "4:3"}
    }));
    let merged = build_structured_prompt(&existing);
    assert_eq!(merged["refinement_instruction"], "add snow");
    assert_eq!(merged["short_description"], "add snow");
    assert_eq!(merged["lighting"]["conditions"], "dusk");
    assert_eq!(merged["aspect_ratio"], "4:3");
}

#[test]
fn image_urls_must_be_safe_https_and_prompts_may_come_back_as_text() {
    assert_eq!(
        extract_image_url(&json!({"result": {"image_url": "https://cdn.x/a.png"}})).as_deref(),
        Some("https://cdn.x/a.png")
    );
    assert_eq!(
        extract_image_url(&json!({"output": ["https://cdn.x/b.png"]})).as_deref(),
        Some("https://cdn.x/b.png")
    );
    assert_eq!(
        extract_image_url(&json!({"images": [{"image_url": "https://cdn.x/c.png"}]})).as_deref(),
        Some("https://cdn.x/c.png")
    );
    assert!(extract_image_url(&json!({"image_url": "http://cdn.x/a.png"})).is_none());
    assert!(extract_image_url(&json!({"image_url": "https://x/\"onerror=1"})).is_none());
    assert!(extract_image_url(&json!({"status": "queued"})).is_none());
    let text = json!({"structured_prompt": "{\"style_medium\":\"ink\"}"});
    assert_eq!(
        extract_structured_prompt(&text).unwrap()["style_medium"],
        "ink"
    );
    assert!(extract_structured_prompt(&json!({"structured_prompt": "[1]"})).is_none());
}

#[test]
fn access_prefers_bria_then_fal_then_replicate_and_hides_the_token() {
    let only_fal =
        FiboAccess::detect(|name| (name == "FAL_KEY").then(|| "fal-secret".to_string())).unwrap();
    assert_eq!(only_fal.provider, FiboProvider::Fal);
    assert_eq!(
        only_fal.endpoint,
        "https://fal.run/fal-ai/bria/fibo/generate"
    );
    assert!(!format!("{only_fal:?}").contains("fal-secret"));
    let all = FiboAccess::detect(|_| Some("t".into())).unwrap();
    assert_eq!(all.provider, FiboProvider::Bria);
    assert!(FiboAccess::detect(|_| Some("  ".into())).is_none());
    let seeded = FiboRequest::from_action(&json!({"prompt": "p", "seed": 3}));
    let payload = FiboProvider::Replicate.payload(&json!({}), &seeded);
    assert_eq!(payload["input"]["seed"], 3);
    assert_eq!(FiboProvider::Bria.payload(&json!({}), &seeded)["seed"], 3);
}

#[test]
fn cards_escape_text_and_show_images_only_for_safe_urls() {
    let schema = FiboResult {
        image_url: None,
        structured_prompt: json!({"short_description": "<b>fox</b>"}),
        provider: SCHEMA_ONLY.into(),
        note: "no key".into(),
    };
    let html = wrap_fibo_output_html("Fox <1>", &schema);
    assert!(html.contains("<title>Fox &lt;1&gt;</title>"));
    assert!(html.contains("<b>Schema-only preview</b><span>no key</span>"));
    assert!(html.contains("&lt;b&gt;fox&lt;/b&gt;"));
    assert!(!html.contains("<img"));
    let image = FiboResult {
        image_url: Some("https://cdn.x/f.png".into()),
        ..schema
    };
    assert!(
        wrap_fibo_output_html("Fox", &image)
            .contains(r#"<img src="https://cdn.x/f.png" alt="Fox""#)
    );
}
