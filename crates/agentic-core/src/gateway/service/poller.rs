use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::{Duration, Instant};

use crate::gateway::{Gateway, IncomingMessage, MessagePlatform};

pub const POLL_RETRY_DELAY: Duration = Duration::from_secs(5);
const STOP_CHECK_INTERVAL: Duration = Duration::from_millis(100);

pub type StatusReport = Arc<dyn Fn(Option<&str>) + Send + Sync>;

pub struct PollContext {
    pub stop: Arc<AtomicBool>,
    pub sink: Sender<IncomingMessage>,
    pub report: StatusReport,
    pub retry_delay: Duration,
}

pub fn poll_loop<P: MessagePlatform>(gateway: &Gateway<P>, context: &PollContext) {
    let mut offset = None;
    let mut last_error: Option<String> = None;
    let mut reported_ready = false;
    while !context.stop.load(Ordering::SeqCst) {
        match gateway.poll_once(offset) {
            Ok(batch) => {
                offset = batch.next_offset;
                if !reported_ready || last_error.take().is_some() {
                    (context.report)(None);
                    reported_ready = true;
                }
                for message in batch.messages {
                    if context.sink.send(message).is_err() {
                        return;
                    }
                }
            }
            Err(error) => {
                if last_error.as_deref() != Some(error.0.as_str()) {
                    (context.report)(Some(&error.0));
                    last_error = Some(error.0);
                }
                sleep_unless_stopped(&context.stop, context.retry_delay);
            }
        }
    }
}

fn sleep_unless_stopped(stop: &AtomicBool, total: Duration) {
    let deadline = Instant::now() + total;
    while Instant::now() < deadline && !stop.load(Ordering::SeqCst) {
        thread::sleep(STOP_CHECK_INTERVAL);
    }
}
