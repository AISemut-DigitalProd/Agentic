use serde_json::json;
use wiremock::matchers::{body_string_contains, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

pub async fn mount_discovery(mock: &MockServer, with_registration: bool) {
    let uri = mock.uri();
    let challenge =
        format!("Bearer resource_metadata=\"{uri}/.well-known/oauth-protected-resource/mcp\"");
    Mock::given(method("POST"))
        .and(path("/mcp"))
        .respond_with(ResponseTemplate::new(401).insert_header("WWW-Authenticate", challenge))
        .mount(mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/.well-known/oauth-protected-resource/mcp"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "resource": format!("{uri}/mcp"),
            "authorization_servers": [uri],
            "scopes_supported": ["read", "write"]
        })))
        .mount(mock)
        .await;
    let mut metadata = json!({
        "issuer": uri,
        "authorization_endpoint": format!("{uri}/authorize"),
        "token_endpoint": format!("{uri}/token"),
    });
    if with_registration {
        metadata["registration_endpoint"] = json!(format!("{uri}/register"));
    }
    Mock::given(method("GET"))
        .and(path("/.well-known/oauth-authorization-server"))
        .respond_with(ResponseTemplate::new(200).set_body_json(metadata))
        .mount(mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/register"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"client_id": "cid-1"})))
        .mount(mock)
        .await;
}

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
