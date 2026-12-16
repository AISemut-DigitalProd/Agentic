use std::future::Future;
use std::pin::Pin;

use serde_json::Value;

use super::rpc::METHOD_NOT_FOUND;

pub type HandlerFuture = Pin<Box<dyn Future<Output = Result<Value, (i64, String)>> + Send>>;

pub trait ServerRequestHandler: Send + Sync {
    fn handle(&self, method: &str, params: Value) -> HandlerFuture;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RejectServerRequests;

impl ServerRequestHandler for RejectServerRequests {
    fn handle(&self, method: &str, _params: Value) -> HandlerFuture {
        let message = format!("Method not supported by client: {method}");
        Box::pin(async move { Err((METHOD_NOT_FOUND, message)) })
    }
}
