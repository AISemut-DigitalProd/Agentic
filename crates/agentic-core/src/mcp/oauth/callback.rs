use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use url::Url;

pub const CALLBACK_DEADLINE: Duration = Duration::from_secs(180);
pub const CALLBACK_PATH: &str = "/callback";
const LOOPBACK_BIND: &str = "127.0.0.1:0";
const REQUEST_BYTES: usize = 4096;
const READ_TIMEOUT: Duration = Duration::from_secs(2);
const NOT_FOUND: &[u8] = b"HTTP/1.1 404 Not Found\r\nConnection: close\r\n\r\n";
const BAD_REQUEST: &[u8] = b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n";

pub struct CallbackServer {
    listener: TcpListener,
    pub redirect_uri: String,
}

pub struct CallbackHit {
    pub code: String,
    stream: TcpStream,
}

impl CallbackServer {
    pub async fn bind() -> Result<Self, String> {
        let listener = TcpListener::bind(LOOPBACK_BIND)
            .await
            .map_err(|error| error.to_string())?;
        let port = listener
            .local_addr()
            .map_err(|error| error.to_string())?
            .port();
        Ok(Self {
            listener,
            redirect_uri: format!("http://127.0.0.1:{port}{CALLBACK_PATH}"),
        })
    }

    pub async fn wait_for_code(self, expected_state: &str) -> Result<CallbackHit, String> {
        let wait = self.accept_until_code(expected_state);
        tokio::time::timeout(CALLBACK_DEADLINE, wait)
            .await
            .map_err(|_| "OAuth callback timed out".to_string())?
    }

    async fn accept_until_code(&self, expected_state: &str) -> Result<CallbackHit, String> {
        loop {
            let (mut stream, _) = self
                .listener
                .accept()
                .await
                .map_err(|error| error.to_string())?;
            let Some(path) = read_request_path(&mut stream).await else {
                continue;
            };
            let url = Url::parse(&format!("http://127.0.0.1{path}")).ok();
            let Some(url) = url.filter(|url| url.path() == CALLBACK_PATH) else {
                let _ = stream.write_all(NOT_FOUND).await;
                continue;
            };
            let param = |name: &str| {
                url.query_pairs()
                    .find(|(key, _)| key == name)
                    .map(|(_, value)| value.into_owned())
            };
            match (param("code"), param("state")) {
                (Some(code), Some(state)) if state == expected_state => {
                    return Ok(CallbackHit { code, stream });
                }
                _ => {
                    let _ = stream.write_all(BAD_REQUEST).await;
                }
            }
        }
    }
}

impl CallbackHit {
    pub async fn respond(mut self, html: &str) {
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}",
            html.len()
        );
        let _ = self.stream.write_all(response.as_bytes()).await;
    }
}

async fn read_request_path(stream: &mut TcpStream) -> Option<String> {
    let mut buffer = [0u8; REQUEST_BYTES];
    let read = tokio::time::timeout(READ_TIMEOUT, stream.read(&mut buffer)).await;
    let count = read.ok()?.ok()?;
    let request = String::from_utf8_lossy(&buffer[..count]);
    let line = request.lines().next()?;
    line.split_whitespace().nth(1).map(str::to_string)
}
