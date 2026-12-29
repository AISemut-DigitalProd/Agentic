use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::http::HttpRequest;
use crate::limits::Limits;
use crate::runner::{EchoRunner, FailingRunner, TaskRunner};
use crate::server::{COMPLETIONS_PATH, POST, STREAM_FIELD, handle, serve_with_limits};

const TOKEN: &str = "test-token";
const SHORT_TIMEOUT: Duration = Duration::from_millis(100);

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

async fn exchange(address: std::net::SocketAddr, body: &Value) -> String {
    let body = body.to_string();
    let raw = format!(
        "POST {COMPLETIONS_PATH} HTTP/1.1\r\nAuthorization: Bearer {TOKEN}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    let mut stream = TcpStream::connect(address).await.unwrap();
    stream.write_all(raw.as_bytes()).await.unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).await.unwrap();
    response
}

async fn spawn_server(limits: Limits) -> std::net::SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let runner: Arc<dyn TaskRunner> = Arc::new(EchoRunner);
    tokio::spawn(serve_with_limits(listener, TOKEN.into(), runner, limits));
    address
}

#[tokio::test]
async fn runs_task_and_wraps_reply() {
    let request = post(&chat("hello"), Some("Bearer test-token"));
    let outcome = handle(&request, TOKEN, &EchoRunner).await;
    assert_eq!(outcome.status, 200);
    assert!(!outcome.stream);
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
    let outcome = handle(&request, TOKEN, &FailingRunner).await;
    assert_eq!(outcome.status, 500);
}

#[tokio::test]
async fn loopback_round_trip() {
    let address = spawn_server(Limits::default()).await;
    let response = exchange(address, &chat("ping")).await;
    assert!(response.starts_with("HTTP/1.1 200 OK"));
    assert!(response.contains("done: ping"));
}

#[tokio::test]
async fn loopback_streams_sse_when_requested() {
    let address = spawn_server(Limits::default()).await;
    let mut body = chat("ping");
    body[STREAM_FIELD] = Value::Bool(true);
    let response = exchange(address, &body).await;
    assert!(response.contains("Content-Type: text/event-stream"));
    assert!(response.contains("done: ping"));
    assert!(response.ends_with("data: [DONE]\n\n"));
}

#[tokio::test]
async fn idle_connection_times_out_with_408() {
    let limits = Limits {
        read_timeout: SHORT_TIMEOUT,
        ..Limits::default()
    };
    let address = spawn_server(limits).await;
    let mut stream = TcpStream::connect(address).await.unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).await.unwrap();
    assert!(response.starts_with("HTTP/1.1 408 Request Timeout"));
}

#[tokio::test]
async fn oversize_header_line_gets_431() {
    let address = spawn_server(Limits::default()).await;
    let raw = format!(
        "POST {COMPLETIONS_PATH} HTTP/1.1\r\nX-Big: {}\r\n\r\n",
        "a".repeat(crate::http::MAX_HEADER_LINE_BYTES + 1)
    );
    let mut stream = TcpStream::connect(address).await.unwrap();
    stream.write_all(raw.as_bytes()).await.unwrap();
    let mut response = String::new();
    let _ = stream.read_to_string(&mut response).await;
    assert!(response.starts_with("HTTP/1.1 431 Request Header Fields Too Large"));
}

#[tokio::test]
async fn connections_beyond_the_cap_get_503() {
    let limits = Limits {
        max_connections: 1,
        ..Limits::default()
    };
    let address = spawn_server(limits).await;
    let _holder = TcpStream::connect(address).await.unwrap();
    tokio::time::sleep(SHORT_TIMEOUT).await;
    let mut rejected = TcpStream::connect(address).await.unwrap();
    let mut response = String::new();
    rejected.read_to_string(&mut response).await.unwrap();
    assert!(response.starts_with("HTTP/1.1 503 Service Unavailable"));
}
