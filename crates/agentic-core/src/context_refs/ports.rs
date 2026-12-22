use std::future::Future;
use std::pin::Pin;

pub type DiffFuture<'a> = Pin<Box<dyn Future<Output = Result<String, String>> + Send + 'a>>;
pub type UrlFuture<'a> = Pin<Box<dyn Future<Output = Result<String, String>> + Send + 'a>>;

pub trait DiffPort: Send + Sync {
    fn diff(&self, staged: bool) -> DiffFuture<'_>;
}

pub trait UrlPort: Send + Sync {
    fn fetch(&self, url: &str) -> UrlFuture<'_>;
}
