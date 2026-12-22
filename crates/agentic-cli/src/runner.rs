use std::future::Future;
use std::pin::Pin;

pub type RunFuture<'a> = Pin<Box<dyn Future<Output = Result<String, String>> + Send + 'a>>;

pub trait TaskRunner: Send + Sync {
    fn run<'a>(&'a self, task: &'a str) -> RunFuture<'a>;
}

#[cfg(test)]
pub struct EchoRunner;

#[cfg(test)]
impl TaskRunner for EchoRunner {
    fn run<'a>(&'a self, task: &'a str) -> RunFuture<'a> {
        Box::pin(async move { Ok(format!("done: {task}")) })
    }
}

#[cfg(test)]
pub struct FailingRunner;

#[cfg(test)]
impl TaskRunner for FailingRunner {
    fn run<'a>(&'a self, _task: &'a str) -> RunFuture<'a> {
        Box::pin(async { Err("runner failed".to_string()) })
    }
}
