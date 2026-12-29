use std::time::Duration;

pub const REQUEST_READ_TIMEOUT: Duration = Duration::from_secs(30);
pub const MAX_CONCURRENT_CONNECTIONS: usize = 64;
pub const TASK_TIMEOUT: Duration = Duration::from_secs(600);
pub const READ_TIMEOUT_MESSAGE: &str = "timed out waiting for the request";
pub const BUSY_MESSAGE: &str = "too many concurrent connections";
pub const TASK_TIMEOUT_MESSAGE: &str = "the task did not finish in time";

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub read_timeout: Duration,
    pub task_timeout: Duration,
    pub max_connections: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            read_timeout: REQUEST_READ_TIMEOUT,
            task_timeout: TASK_TIMEOUT,
            max_connections: MAX_CONCURRENT_CONNECTIONS,
        }
    }
}
