use std::sync::Mutex;

use agentic_core::documents::{
    ImageGenerator, ImageProvider, ImageRequest, ImageResponse, free_image_provider,
    generate_image, pick_image_provider,
};
use agentic_core::llm::ModelSpec;
use agentic_core::settings::AgentSettings;

struct RecordingGenerator {
    seen: Mutex<Vec<String>>,
    images: Vec<Vec<u8>>,
}

impl RecordingGenerator {
    fn returning(images: Vec<Vec<u8>>) -> Self {
        Self {
            seen: Mutex::new(Vec::new()),
            images,
        }
    }
}

impl ImageGenerator for RecordingGenerator {
    fn generate(
        &self,
        provider: &ImageProvider,
        request: &ImageRequest,
    ) -> Result<ImageResponse, String> {
        self.seen
            .lock()
            .unwrap()
            .push(format!("{}:{}", provider.model, request.prompt));
        Ok(ImageResponse {
            images: self.images.clone(),
        })
    }
}

fn spec(label: &str, base_url: &str, model: &str, tags: &str) -> ModelSpec {
    ModelSpec {
        label: label.to_string(),
        base_url: base_url.to_string(),
        model: model.to_string(),
        api_key: "secret-key".to_string(),
        tags: tags.to_string(),
        ..ModelSpec::default()
    }
}

fn settings(models: Vec<ModelSpec>) -> AgentSettings {
    AgentSettings {
        models,
        ..AgentSettings::default()
    }
}

#[test]
fn picks_first_configured_model_tagged_image() {
    let settings = settings(vec![
        spec("chat", "https://a.example", "chat-1", "fast"),
        spec("paint", "https://b.example", "img-1", "vision, image"),
        spec("other", "https://c.example", "img-2", "image"),
    ]);
    let provider = pick_image_provider(&settings, None).unwrap();
    assert_eq!(provider.label, "paint");
    assert_eq!(provider.model, "img-1");
}

#[test]
fn preferred_label_selects_a_specific_provider() {
    let settings = settings(vec![
        spec("paint", "https://b.example", "img-1", "image"),
        spec("other", "https://c.example", "img-2", "IMAGE"),
    ]);
    let provider = pick_image_provider(&settings, Some("other")).unwrap();
    assert_eq!(provider.model, "img-2");
    assert!(pick_image_provider(&settings, Some("missing")).is_err());
}

#[test]
fn unconfigured_or_untagged_models_are_never_picked() {
    let settings = settings(vec![
        spec("blank", "", "img-1", "image"),
        spec("chat", "https://a.example", "chat-1", "imagery"),
    ]);
    assert!(pick_image_provider(&settings, None).unwrap().is_free());
}

#[test]
fn provider_debug_hides_the_api_key() {
    let settings = settings(vec![spec("paint", "https://b.example", "img-1", "image")]);
    let provider = pick_image_provider(&settings, None).unwrap();
    assert!(!format!("{provider:?}").contains("secret-key"));
}

#[test]
fn generates_through_the_picked_provider() {
    let settings = settings(vec![spec("paint", "https://b.example", "img-1", "image")]);
    let generator = RecordingGenerator::returning(vec![vec![1, 2, 3]]);
    let response =
        generate_image(&settings, None, &generator, &ImageRequest::new("a red fox")).unwrap();
    assert_eq!(response.images, vec![vec![1, 2, 3]]);
    assert_eq!(*generator.seen.lock().unwrap(), vec!["img-1:a red fox"]);
}

#[test]
fn rejects_bad_requests_before_calling_the_provider() {
    let settings = settings(vec![spec("paint", "https://b.example", "img-1", "image")]);
    let generator = RecordingGenerator::returning(vec![vec![1]]);
    assert!(generate_image(&settings, None, &generator, &ImageRequest::new("  ")).is_err());
    let mut too_many = ImageRequest::new("fox");
    too_many.count = 9;
    assert!(generate_image(&settings, None, &generator, &too_many).is_err());
    assert!(generator.seen.lock().unwrap().is_empty());
}

#[test]
fn empty_provider_response_is_an_error() {
    let settings = settings(vec![spec("paint", "https://b.example", "img-1", "image")]);
    let generator = RecordingGenerator::returning(Vec::new());
    assert!(generate_image(&settings, None, &generator, &ImageRequest::new("fox")).is_err());
}

#[test]
fn missing_provider_falls_back_to_the_free_service() {
    let generator = RecordingGenerator::returning(vec![vec![1]]);
    let result = generate_image(
        &AgentSettings::default(),
        None,
        &generator,
        &ImageRequest::new("fox"),
    );
    assert!(result.is_ok());
    assert_eq!(
        *generator.seen.lock().unwrap(),
        vec![format!("{}:fox", free_image_provider().model)]
    );
}
