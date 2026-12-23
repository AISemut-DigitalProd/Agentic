use std::time::Duration;

use reqwest::StatusCode;
use reqwest::header::{ETAG, IF_NONE_MATCH};
use serde_json::Value;

use super::port::{FetchOutcome, MODELS_DEV_URL, RegistryFetchPort, RegistryFuture};

const FETCH_TIMEOUT: Duration = Duration::from_secs(30);

pub struct HttpRegistryPort {
    http: reqwest::Client,
    url: String,
}

impl HttpRegistryPort {
    pub fn new(http: reqwest::Client, url: impl Into<String>) -> Self {
        Self {
            http,
            url: url.into(),
        }
    }

    pub fn models_dev(http: reqwest::Client) -> Self {
        Self::new(http, MODELS_DEV_URL)
    }

    async fn download(&self, etag: Option<&str>) -> Result<FetchOutcome, String> {
        let mut request = self.http.get(&self.url).timeout(FETCH_TIMEOUT);
        if let Some(etag) = etag {
            request = request.header(IF_NONE_MATCH, etag);
        }
        let response = request.send().await.map_err(describe)?;
        let status = response.status();
        if status == StatusCode::NOT_MODIFIED {
            return Ok(FetchOutcome::NotModified);
        }
        if !status.is_success() {
            return Err(format!("HTTP {}", status.as_u16()));
        }
        let etag = response
            .headers()
            .get(ETAG)
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        let registry: Value = response.json().await.map_err(describe)?;
        Ok(FetchOutcome::Fresh { registry, etag })
    }
}

impl RegistryFetchPort for HttpRegistryPort {
    fn fetch<'a>(&'a self, etag: Option<&'a str>) -> RegistryFuture<'a> {
        Box::pin(self.download(etag))
    }
}

fn describe(error: reqwest::Error) -> String {
    error.without_url().to_string()
}
