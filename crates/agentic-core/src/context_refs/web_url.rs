use super::ports::{UrlFuture, UrlPort};
use crate::net::{FetchPolicy, web_extract};

#[derive(Debug, Clone, Copy, Default)]
pub struct WebUrlPort;

impl UrlPort for WebUrlPort {
    fn fetch(&self, url: &str) -> UrlFuture<'_> {
        let url = url.to_string();
        Box::pin(async move { web_extract(&url, &FetchPolicy::public()).await })
    }
}
