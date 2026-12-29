use tokio::io::{
    AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader,
};

pub const MAX_BODY_BYTES: usize = 1 << 20;
pub const MAX_HEADER_LINE_BYTES: usize = 8 * 1024;
pub const MAX_HEADER_COUNT: usize = 100;
pub const MAX_HEADER_BYTES: usize = 64 * 1024;
pub const CONNECTION_CLOSE: &str = "close";
pub const HEADERS_TOO_LARGE_MESSAGE: &str = "request headers are too large";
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

#[derive(Debug, PartialEq)]
pub enum RequestError {
    Malformed(String),
    HeadersTooLarge,
}

impl RequestError {
    pub fn message(&self) -> &str {
        match self {
            RequestError::Malformed(message) => message,
            RequestError::HeadersTooLarge => HEADERS_TOO_LARGE_MESSAGE,
        }
    }
}

fn malformed(message: impl ToString) -> RequestError {
    RequestError::Malformed(message.to_string())
}

pub fn parse_request_line(line: &str) -> Option<(String, String)> {
    let mut parts = line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    Some((method, path))
}

async fn read_bounded_line<R: AsyncBufRead + Unpin>(
    reader: &mut R,
    line: &mut String,
) -> Result<(), RequestError> {
    line.clear();
    let mut limited = reader.take(MAX_HEADER_LINE_BYTES as u64 + 1);
    limited.read_line(line).await.map_err(malformed)?;
    if line.len() > MAX_HEADER_LINE_BYTES {
        return Err(RequestError::HeadersTooLarge);
    }
    Ok(())
}

pub async fn read_request<R: AsyncReadExt + Unpin>(reader: R) -> Result<HttpRequest, RequestError> {
    let mut reader = BufReader::new(reader);
    let mut line = String::new();
    read_bounded_line(&mut reader, &mut line).await?;
    let (method, path) =
        parse_request_line(&line).ok_or_else(|| malformed("malformed request line"))?;
    let mut authorization = None;
    let mut length = 0usize;
    let mut header_count = 0usize;
    let mut header_bytes = 0usize;
    loop {
        read_bounded_line(&mut reader, &mut line).await?;
        if line == HEADER_END || line.is_empty() {
            break;
        }
        header_count += 1;
        header_bytes += line.len();
        if header_count > MAX_HEADER_COUNT || header_bytes > MAX_HEADER_BYTES {
            return Err(RequestError::HeadersTooLarge);
        }
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        match name.trim().to_ascii_lowercase().as_str() {
            CONTENT_LENGTH => {
                length = value
                    .trim()
                    .parse()
                    .map_err(|_| malformed("bad content-length"))?
            }
            AUTHORIZATION => authorization = Some(value.trim().to_string()),
            _ => {}
        }
    }
    if length > MAX_BODY_BYTES {
        return Err(malformed("body too large"));
    }
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body).await.map_err(malformed)?;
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
