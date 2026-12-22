use std::future::Future;
use std::pin::Pin;

pub type RunFuture<'a> = Pin<Box<dyn Future<Output = Result<String, String>> + Send + 'a>>;

pub const UNCONFIGURED_MESSAGE: &str = "no headless runtime is wired into this build";

pub trait TaskRunner: Send + Sync {
    fn run<'a>(&'a self, task: &'a str) -> RunFuture<'a>;
}

pub struct UnconfiguredRunner;

impl TaskRunner for UnconfiguredRunner {
    fn run<'a>(&'a self, _task: &'a str) -> RunFuture<'a> {
        Box::pin(async { Err(UNCONFIGURED_MESSAGE.to_string()) })
    }
}

#[cfg(test)]
pub struct EchoRunner;

#[cfg(test)]
impl TaskRunner for EchoRunner {
    fn run<'a>(&'a self, task: &'a str) -> RunFuture<'a> {
        Box::pin(async move { Ok(format!("done: {task}")) })
    }
}
