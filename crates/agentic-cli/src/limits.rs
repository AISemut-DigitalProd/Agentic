use std::time::Duration;

pub const REQUEST_READ_TIMEOUT: Duration = Duration::from_secs(30);
pub const TASK_TIMEOUT: Duration = Duration::from_secs(600);
pub const READ_TIMEOUT_MESSAGE: &str = "timed out waiting for the request";
pub const TASK_TIMEOUT_MESSAGE: &str = "the task did not finish in time";

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub read_timeout: Duration,
    pub task_timeout: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            read_timeout: REQUEST_READ_TIMEOUT,
            task_timeout: TASK_TIMEOUT,
        }
    }
}
