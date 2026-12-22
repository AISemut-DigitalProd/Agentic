use agentic_core::documents::{HttpImageGenerator, ImageGenerator, ImageProvider, ImageRequest};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::json;
use wiremock::matchers::{body_partial_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const PNG_BYTES: [u8; 4] = [0x89, 0x50, 0x4e, 0x47];
const API_KEY: &str = "test-key";

fn provider(base_url: String) -> ImageProvider {
    ImageProvider {
        label: "painter".into(),
        base_url,
        model: "img-1".into(),
        api_key: API_KEY.into(),
    }
}

fn generator() -> HttpImageGenerator {
    HttpImageGenerator::new(reqwest::Client::new(), tokio::runtime::Handle::current())
}

async fn generate(
    provider: ImageProvider,
    request: ImageRequest,
) -> Result<agentic_core::documents::ImageResponse, String> {
    let generator = generator();
    tokio::task::spawn_blocking(move || generator.generate(&provider, &request))
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn posts_to_images_generations_and_decodes_base64() {
    let server = MockServer::start().await;
    let encoded = STANDARD.encode(PNG_BYTES);
    Mock::given(method("POST"))
        .and(path("/v1/images/generations"))
        .and(header("authorization", "Bearer test-key"))
        .and(body_partial_json(
            json!({"model": "img-1", "prompt": "kucing", "n": 2, "size": "512x512"}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"b64_json": encoded}, {"b64_json": encoded}]
        })))
        .mount(&server)
        .await;
    let mut request = ImageRequest::new("kucing");
    request.count = 2;
    request.size = Some("512x512".into());
    let response = generate(provider(format!("{}/v1/", server.uri())), request)
        .await
        .unwrap();
    assert_eq!(response.images, vec![PNG_BYTES.to_vec(); 2]);
}

#[tokio::test(flavor = "multi_thread")]
async fn reports_provider_errors() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(401).set_body_json(json!({"error": {"message": "bad key"}})),
        )
        .mount(&server)
        .await;
    let error = generate(provider(server.uri()), ImageRequest::new("kucing"))
        .await
        .unwrap_err();
    assert!(error.contains("401") && error.contains("bad key"));
}

#[tokio::test(flavor = "multi_thread")]
async fn rejects_responses_without_image_data() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": [{}]})))
        .mount(&server)
        .await;
    let error = generate(provider(server.uri()), ImageRequest::new("kucing"))
        .await
        .unwrap_err();
    assert!(error.contains("no image data"));
}
