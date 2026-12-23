use agentic_core::gateway::telegram::{ReqwestTransport, TelegramPlatform};
use agentic_core::gateway::{ChatId, MessagePlatform, Photo};
use serde_json::json;
use tokio::runtime::Handle;
use wiremock::matchers::{body_string_contains, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const TOKEN: &str = "123:abc";

fn platform(server: &MockServer, dir: &std::path::Path) -> TelegramPlatform<ReqwestTransport> {
    let transport = ReqwestTransport::new(TOKEN.into(), Handle::current(), dir.to_path_buf())
        .with_base(&server.uri());
    TelegramPlatform::new(transport)
}

fn ok(result: serde_json::Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "ok": true, "result": result }))
}

#[tokio::test(flavor = "multi_thread")]
async fn get_me_returns_the_bot_username() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/bot123:abc/getMe"))
        .respond_with(ok(json!({ "username": "semut_bot" })))
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let platform = platform(&server, dir.path());
    let name = tokio::task::spawn_blocking(move || platform.bot_username())
        .await
        .unwrap();
    assert_eq!(name.unwrap(), "semut_bot");
}

#[tokio::test(flavor = "multi_thread")]
async fn telegram_errors_surface_the_description_without_the_token() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(401)
                .set_body_json(json!({ "ok": false, "description": "Unauthorized" })),
        )
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let platform = platform(&server, dir.path());
    let error = tokio::task::spawn_blocking(move || platform.send_text(ChatId(1), "hi"))
        .await
        .unwrap()
        .unwrap_err();
    assert_eq!(error.0, "Unauthorized");
}

#[tokio::test(flavor = "multi_thread")]
async fn local_photo_is_uploaded_as_multipart() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/bot123:abc/sendPhoto"))
        .and(body_string_contains("filename=\"shot.png\""))
        .and(body_string_contains("name=\"caption\""))
        .respond_with(ok(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let shot = dir.path().join("shot.png");
    std::fs::write(&shot, b"png-bytes").unwrap();
    let platform = platform(&server, dir.path());
    let photo = Photo {
        source: shot.display().to_string(),
        caption: "layar".into(),
    };
    tokio::task::spawn_blocking(move || platform.send_photo(ChatId(1), &photo))
        .await
        .unwrap()
        .unwrap();
}
