use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};

pub const MAX_BODY_BYTES: usize = 1 << 20;
pub const CONNECTION_CLOSE: &str = "close";
const CONTENT_LENGTH: &str = "content-length";
const AUTHORIZATION: &str = "authorization";
const HEADER_END: &str = "\r\n";

#[derive(Debug, PartialEq)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub authorization: Option<String>,
    pub body: Vec<u8>,
}

pub fn parse_request_line(line: &str) -> Option<(String, String)> {
    let mut parts = line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    Some((method, path))
}

pub async fn read_request<R: AsyncReadExt + Unpin>(reader: R) -> Result<HttpRequest, String> {
    let mut reader = BufReader::new(reader);
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .await
        .map_err(|e| e.to_string())?;
    let (method, path) = parse_request_line(&line).ok_or("malformed request line")?;
    let mut authorization = None;
    let mut length = 0usize;
    loop {
        line.clear();
        reader
            .read_line(&mut line)
            .await
            .map_err(|e| e.to_string())?;
        if line == HEADER_END || line.is_empty() {
            break;
        }
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        match name.trim().to_ascii_lowercase().as_str() {
            CONTENT_LENGTH => length = value.trim().parse().map_err(|_| "bad content-length")?,
            AUTHORIZATION => authorization = Some(value.trim().to_string()),
            _ => {}
        }
    }
    if length > MAX_BODY_BYTES {
        return Err("body too large".into());
    }
    let mut body = vec![0u8; length];
    reader
        .read_exact(&mut body)
        .await
        .map_err(|e| e.to_string())?;
    Ok(HttpRequest {
        method,
        path,
        authorization,
        body,
    })
}

pub fn render_response(status: u16, reason: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: {CONNECTION_CLOSE}\r\n\r\n{body}",
        body.len()
    )
}

pub async fn write_response<W: AsyncWrite + Unpin>(
    writer: &mut W,
    status: u16,
    reason: &str,
    body: &str,
) -> Result<(), String> {
    write_payload(writer, &render_response(status, reason, body)).await
}

pub async fn write_payload<W: AsyncWrite + Unpin>(
    writer: &mut W,
    payload: &str,
) -> Result<(), String> {
    writer
        .write_all(payload.as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    writer.shutdown().await.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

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
            "POST / HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            MAX_BODY_BYTES + 1
        );
        assert!(read_request(raw.as_bytes()).await.is_err());
    }

    #[test]
    fn renders_status_and_length() {
        let text = render_response(200, "OK", "{}");
        assert!(text.starts_with("HTTP/1.1 200 OK"));
        assert!(text.contains("Content-Length: 2"));
    }
}
