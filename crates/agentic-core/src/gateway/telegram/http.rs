use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use reqwest::RequestBuilder;
use serde_json::Value;
use tokio::runtime::Handle;

use super::multipart::{FilePart, build_multipart};
use super::platform::HttpTransport;

pub const TELEGRAM_API_BASE: &str = "https://api.telegram.org";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const POLL_GRACE_SECS: u64 = 10;
const MAX_DOWNLOAD_BYTES: usize = 20 * 1024 * 1024;
const FALLBACK_FILE_NAME: &str = "download.bin";
const TELEGRAM_FAILURE: &str = "Telegram request failed";
const NOT_JSON: &str = "Telegram returned a response that is not JSON";
const TOO_LARGE: &str = "Telegram file is larger than the download limit";

pub struct ReqwestTransport {
    client: reqwest::Client,
    base: String,
    token: String,
    runtime: Handle,
    download_dir: PathBuf,
}

impl ReqwestTransport {
    pub fn new(token: String, runtime: Handle, download_dir: PathBuf) -> Self {
        Self {
            client: reqwest::Client::new(),
            base: TELEGRAM_API_BASE.into(),
            token,
            runtime,
            download_dir,
        }
    }

    pub fn with_base(mut self, base: &str) -> Self {
        self.base = base.trim_end_matches('/').into();
        self
    }

    fn method_url(&self, method: &str) -> String {
        format!("{}/bot{}/{method}", self.base, self.token)
    }

    fn file_url(&self, remote_path: &str) -> String {
        format!("{}/file/bot{}/{remote_path}", self.base, self.token)
    }

    fn send_for_envelope(&self, request: RequestBuilder) -> Result<Value, String> {
        self.runtime.block_on(async {
            let response = request.send().await.map_err(describe)?;
            let text = response.text().await.map_err(describe)?;
            parse_envelope(&text)
        })
    }
}

impl HttpTransport for ReqwestTransport {
    fn post_json(&self, method: &str, body: &Value) -> Result<Value, String> {
        let wait = body["timeout"].as_u64().unwrap_or_default();
        let timeout = REQUEST_TIMEOUT.max(Duration::from_secs(wait + POLL_GRACE_SECS));
        let request = self
            .client
            .post(self.method_url(method))
            .timeout(timeout)
            .json(body);
        self.send_for_envelope(request)
    }

    fn post_file(
        &self,
        method: &str,
        fields: &[(&str, String)],
        field: &str,
        path: &Path,
    ) -> Result<Value, String> {
        let content = fs::read(path).map_err(|error| error.to_string())?;
        let file_name = file_name_of(path);
        let part = FilePart {
            field,
            file_name: &file_name,
            content: &content,
        };
        let body = build_multipart(fields, &part);
        let request = self
            .client
            .post(self.method_url(method))
            .timeout(REQUEST_TIMEOUT)
            .header(reqwest::header::CONTENT_TYPE, body.content_type)
            .body(body.bytes);
        self.send_for_envelope(request)
    }

    fn download(&self, remote_path: &str) -> Result<String, String> {
        let request = self
            .client
            .get(self.file_url(remote_path))
            .timeout(REQUEST_TIMEOUT);
        let bytes = self.runtime.block_on(async {
            let response = request.send().await.map_err(describe)?;
            if !response.status().is_success() {
                return Err(format!("{TELEGRAM_FAILURE}: {}", response.status()));
            }
            response.bytes().await.map_err(describe)
        })?;
        if bytes.len() > MAX_DOWNLOAD_BYTES {
            return Err(TOO_LARGE.into());
        }
        fs::create_dir_all(&self.download_dir).map_err(|error| error.to_string())?;
        let target = self.download_dir.join(file_name_of(Path::new(remote_path)));
        fs::write(&target, &bytes).map_err(|error| error.to_string())?;
        Ok(target.display().to_string())
    }
}

fn describe(error: reqwest::Error) -> String {
    error.without_url().to_string()
}

fn file_name_of(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(FALLBACK_FILE_NAME)
        .to_string()
}

fn parse_envelope(text: &str) -> Result<Value, String> {
    let envelope: Value = serde_json::from_str(text).map_err(|_| NOT_JSON.to_string())?;
    if envelope["ok"].as_bool() == Some(true) {
        return Ok(envelope);
    }
    Err(envelope["description"]
        .as_str()
        .unwrap_or(TELEGRAM_FAILURE)
        .to_string())
}
