use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;
use tokio::net::{TcpListener, TcpStream};

use crate::auth::authorize;
use crate::http::{HttpRequest, read_request, write_response};
use crate::openai::{completion_response, error_body, task_from_request};
use crate::runner::TaskRunner;

pub const COMPLETIONS_PATH: &str = "/v1/chat/completions";
const POST: &str = "POST";
const INVALID_REQUEST: &str = "invalid_request_error";
const AUTH_ERROR: &str = "authentication_error";
const SERVER_ERROR: &str = "server_error";
const NOT_FOUND_ERROR: &str = "not_found";
const COMPLETION_ID_PREFIX: &str = "chatcmpl-";

pub struct Reply {
    pub status: u16,
    pub reason: &'static str,
    pub body: Value,
}

fn reply(status: u16, reason: &'static str, body: Value) -> Reply {
    Reply {
        status,
        reason,
        body,
    }
}

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

pub async fn handle(request: &HttpRequest, token: &str, runner: &dyn TaskRunner) -> Reply {
    if request.method != POST || request.path != COMPLETIONS_PATH {
        let body = error_body("unknown route", NOT_FOUND_ERROR);
        return reply(404, "Not Found", body);
    }
    if !authorize(request.authorization.as_deref(), token) {
        let body = error_body("invalid bearer token", AUTH_ERROR);
        return reply(401, "Unauthorized", body);
    }
    let Ok(payload) = serde_json::from_slice::<Value>(&request.body) else {
        let body = error_body("body is not valid JSON", INVALID_REQUEST);
        return reply(400, "Bad Request", body);
    };
    let task = match task_from_request(&payload) {
        Ok(task) => task,
        Err(message) => return reply(400, "Bad Request", error_body(&message, INVALID_REQUEST)),
    };
    match runner.run(&task).await {
        Ok(text) => {
            let created = unix_seconds();
            let id = format!("{COMPLETION_ID_PREFIX}{created}");
            reply(
                200,
                "OK",
                completion_response(&payload, &text, &id, created),
            )
        }
        Err(message) => reply(
            500,
            "Internal Server Error",
            error_body(&message, SERVER_ERROR),
        ),
    }
}

async fn serve_connection(mut stream: TcpStream, token: &str, runner: &dyn TaskRunner) {
    let (read_half, mut write_half) = stream.split();
    let outcome = match read_request(read_half).await {
        Ok(request) => handle(&request, token, runner).await,
        Err(message) => reply(400, "Bad Request", error_body(&message, INVALID_REQUEST)),
    };
    let _ = write_response(
        &mut write_half,
        outcome.status,
        outcome.reason,
        &outcome.body.to_string(),
    )
    .await;
}

pub async fn serve(listener: TcpListener, token: String, runner: Arc<dyn TaskRunner>) {
    let token: Arc<str> = token.into();
    while let Ok((stream, _)) = listener.accept().await {
        let token = Arc::clone(&token);
        let runner = Arc::clone(&runner);
        tokio::spawn(async move { serve_connection(stream, &token, runner.as_ref()).await });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::{EchoRunner, UnconfiguredRunner};
    use serde_json::json;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    const TOKEN: &str = "test-token";

    fn post(body: &Value, auth: Option<&str>) -> HttpRequest {
        HttpRequest {
            method: POST.into(),
            path: COMPLETIONS_PATH.into(),
            authorization: auth.map(str::to_string),
            body: body.to_string().into_bytes(),
        }
    }

    fn chat(text: &str) -> Value {
        json!({"messages": [{"role": "user", "content": text}]})
    }

    #[tokio::test]
    async fn runs_task_and_wraps_reply() {
        let request = post(&chat("hello"), Some("Bearer test-token"));
        let outcome = handle(&request, TOKEN, &EchoRunner).await;
        assert_eq!(outcome.status, 200);
        assert_eq!(
            outcome.body["choices"][0]["message"]["content"],
            "done: hello"
        );
    }

    #[tokio::test]
    async fn rejects_missing_token_and_bad_input() {
        let unauthorized = handle(&post(&chat("x"), None), TOKEN, &EchoRunner).await;
        assert_eq!(unauthorized.status, 401);
        let bad = handle(
            &post(&json!({}), Some("Bearer test-token")),
            TOKEN,
            &EchoRunner,
        )
        .await;
        assert_eq!(bad.status, 400);
    }

    #[tokio::test]
    async fn runner_failure_is_500() {
        let request = post(&chat("x"), Some("Bearer test-token"));
        let outcome = handle(&request, TOKEN, &UnconfiguredRunner).await;
        assert_eq!(outcome.status, 500);
    }

    #[tokio::test]
    async fn loopback_round_trip() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(serve(listener, TOKEN.into(), Arc::new(EchoRunner)));
        let body = chat("ping").to_string();
        let raw = format!(
            "POST {COMPLETIONS_PATH} HTTP/1.1\r\nAuthorization: Bearer {TOKEN}\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        let mut stream = TcpStream::connect(address).await.unwrap();
        stream.write_all(raw.as_bytes()).await.unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).await.unwrap();
        assert!(response.starts_with("HTTP/1.1 200 OK"));
        assert!(response.contains("done: ping"));
    }
}
