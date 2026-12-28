#![allow(dead_code)]

use serde_json::json;
use wiremock::matchers::{body_string_contains, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

pub async fn mount_token(mock: &MockServer, grant: &str, access: &str) {
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_string_contains(format!("grant_type={grant}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token": access, "refresh_token": "rt-1", "expires_in": 600
        })))
        .mount(mock)
        .await;
}

pub async fn token_request_body(mock: &MockServer) -> String {
    let requests = mock.received_requests().await.unwrap();
    let token = requests
        .iter()
        .find(|request| request.url.path() == "/token")
        .unwrap();
    String::from_utf8(token.body.clone()).unwrap()
}
