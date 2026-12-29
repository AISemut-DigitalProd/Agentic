use crate::http::*;

const REQUEST_LINE: &str = "POST / HTTP/1.1\r\n";

fn headers(count: usize, value_len: usize) -> String {
    (0..count)
        .map(|index| format!("X-H{index}: {}\r\n", "a".repeat(value_len)))
        .collect()
}

#[tokio::test]
async fn reads_headers_and_body() {
    let raw = "POST /v1/chat/completions HTTP/1.1\r\nAuthorization: Bearer t\r\nContent-Length: 2\r\n\r\n{}";
    let request = read_request(raw.as_bytes()).await.unwrap();
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/v1/chat/completions");
    assert_eq!(request.authorization.as_deref(), Some("Bearer t"));
    assert_eq!(request.body, b"{}");
}

#[tokio::test]
async fn rejects_oversize_body() {
    let raw = format!(
        "{REQUEST_LINE}Content-Length: {}\r\n\r\n",
        MAX_BODY_BYTES + 1
    );
    assert!(matches!(
        read_request(raw.as_bytes()).await,
        Err(RequestError::Malformed(_))
    ));
}

#[tokio::test]
async fn rejects_overlong_header_line() {
    let raw = format!(
        "{REQUEST_LINE}X-Big: {}\r\n\r\n",
        "a".repeat(MAX_HEADER_LINE_BYTES)
    );
    assert_eq!(
        read_request(raw.as_bytes()).await,
        Err(RequestError::HeadersTooLarge)
    );
}

#[tokio::test]
async fn rejects_overlong_request_line() {
    let raw = format!(
        "GET /{} HTTP/1.1\r\n\r\n",
        "a".repeat(MAX_HEADER_LINE_BYTES)
    );
    assert_eq!(
        read_request(raw.as_bytes()).await,
        Err(RequestError::HeadersTooLarge)
    );
}

#[tokio::test]
async fn rejects_too_many_headers() {
    let raw = format!("{REQUEST_LINE}{}\r\n", headers(MAX_HEADER_COUNT + 1, 1));
    assert_eq!(
        read_request(raw.as_bytes()).await,
        Err(RequestError::HeadersTooLarge)
    );
}

#[tokio::test]
async fn accepts_header_count_at_the_cap() {
    let raw = format!("{REQUEST_LINE}{}\r\n", headers(MAX_HEADER_COUNT, 1));
    assert!(read_request(raw.as_bytes()).await.is_ok());
}

#[tokio::test]
async fn rejects_total_header_bytes_over_the_cap() {
    let value_len = MAX_HEADER_LINE_BYTES / 2;
    let count = MAX_HEADER_BYTES / value_len + 1;
    let raw = format!("{REQUEST_LINE}{}\r\n", headers(count, value_len));
    assert!(count <= MAX_HEADER_COUNT);
    assert_eq!(
        read_request(raw.as_bytes()).await,
        Err(RequestError::HeadersTooLarge)
    );
}

#[test]
fn renders_status_and_length() {
    let text = render_response(200, "OK", "{}");
    assert!(text.starts_with("HTTP/1.1 200 OK"));
    assert!(text.contains("Content-Length: 2"));
}
