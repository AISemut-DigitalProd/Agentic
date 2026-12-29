mod dispatcher;
mod driver;
mod poller;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

pub use dispatcher::{BUSY_REPLY, Dispatcher};
pub use driver::{AgentDriver, GateRequest, RunStatus, Submission};
pub use poller::{POLL_RETRY_DELAY, PollContext, StatusReport, poll_loop};

use super::{ChatAllowlist, GateApprovals, Gateway, IncomingMessage, MessagePlatform};
use crate::external::AudioTranscriber;

pub const DRIVE_INTERVAL: Duration = Duration::from_millis(400);
const POLL_THREAD: &str = "gateway-poll";
const DRIVE_THREAD: &str = "gateway-drive";

pub struct ServiceParts<P: MessagePlatform + 'static> {
    pub platform: P,
    pub allowlist: ChatAllowlist,
    pub transcriber: Arc<dyn AudioTranscriber>,
    pub driver: Arc<dyn AgentDriver>,
    pub report: StatusReport,
    pub retry_delay: Duration,
}

#[derive(Clone)]
pub struct ServiceHandle {
    stop: Arc<AtomicBool>,
}

impl ServiceHandle {
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    pub fn is_stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }
}

pub fn spawn_service<P: MessagePlatform + 'static>(parts: ServiceParts<P>) -> ServiceHandle {
    let stop = Arc::new(AtomicBool::new(false));
    let approvals = Arc::new(GateApprovals::default());
    let gateway = Arc::new(Gateway::new(
        parts.platform,
        parts.allowlist,
        parts.transcriber,
        approvals.clone(),
    ));
    let (sink, inbox) = channel();
    let context = PollContext {
        stop: stop.clone(),
        sink,
        report: parts.report,
        retry_delay: parts.retry_delay,
    };
    let poll_gateway = gateway.clone();
    spawn_named(POLL_THREAD, move || poll_loop(&poll_gateway, &context));
    let dispatcher = Dispatcher::new(gateway, parts.driver, approvals);
    let drive_stop = stop.clone();
    spawn_named(DRIVE_THREAD, move || {
        drive_loop(dispatcher, &inbox, &drive_stop)
    });
    ServiceHandle { stop }
}

fn drive_loop<P: MessagePlatform>(
    mut dispatcher: Dispatcher<P>,
    inbox: &mpsc::Receiver<IncomingMessage>,
    stop: &AtomicBool,
) {
    while !stop.load(Ordering::SeqCst) {
        match inbox.recv_timeout(DRIVE_INTERVAL) {
            Ok(message) => dispatcher.ingest(message),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        dispatcher.drive();
    }
}

fn spawn_named(name: &str, work: impl FnOnce() + Send + 'static) {
    thread::Builder::new()
        .name(name.into())
        .spawn(work)
        .map(drop)
        .unwrap_or_default();
}
