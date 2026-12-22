use std::future::Future;
use std::pin::Pin;

use serde_json::Value;

pub const MODELS_DEV_URL: &str = "https://models.dev/api.json";
pub const CACHE_TTL_SECONDS: u64 = 4 * 3600;
pub const RETRY_DELAY_SECONDS: u64 = 300;

#[derive(Debug, Clone, PartialEq)]
pub enum FetchOutcome {
    Fresh {
        registry: Value,
        etag: Option<String>,
    },
    NotModified,
}

pub type RegistryFuture<'a> =
    Pin<Box<dyn Future<Output = Result<FetchOutcome, String>> + Send + 'a>>;

pub trait RegistryFetchPort: Send + Sync {
    fn fetch<'a>(&'a self, etag: Option<&'a str>) -> RegistryFuture<'a>;
}
