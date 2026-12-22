use std::fmt;
use std::sync::Arc;

type UsageCallback = dyn Fn(u64, u64, u64) + Send + Sync;

#[derive(Clone)]
pub struct UsageListener(Arc<UsageCallback>);

impl UsageListener {
    pub fn new(callback: impl Fn(u64, u64, u64) + Send + Sync + 'static) -> Self {
        Self(Arc::new(callback))
    }

    pub fn notify(&self, input: u64, output: u64, cache: u64) {
        (self.0)(input, output, cache);
    }
}

impl fmt::Debug for UsageListener {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("UsageListener")
    }
}
