use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use serde_json::Value;

pub const OSV_QUERY_URL: &str = "https://api.osv.dev/v1/query";
pub const OSV_TIMEOUT: Duration = Duration::from_millis(300);

pub type OsvFuture<'a> = Pin<Box<dyn Future<Output = Result<Value, String>> + Send + 'a>>;

pub trait OsvPort: Send + Sync {
    fn query<'a>(&'a self, body: &'a Value) -> OsvFuture<'a>;
}

pub struct HttpOsvPort {
    client: reqwest::Client,
}

impl Default for HttpOsvPort {
    fn default() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }
}

impl OsvPort for HttpOsvPort {
    fn query<'a>(&'a self, body: &'a Value) -> OsvFuture<'a> {
        Box::pin(async move {
            let response = self
                .client
                .post(OSV_QUERY_URL)
                .timeout(OSV_TIMEOUT)
                .json(body)
                .send()
                .await
                .map_err(|error| error.to_string())?;
            response
                .json::<Value>()
                .await
                .map_err(|error| error.to_string())
        })
    }
}
