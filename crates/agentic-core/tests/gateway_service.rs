mod gateway_support;

use std::sync::atomic::AtomicBool;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use agentic_core::gateway::service::{
    PollContext, ServiceParts, StatusReport, poll_loop, spawn_service,
};
use agentic_core::gateway::{
    Button, ChatAllowlist, ChatId, Gateway, GatewayError, IncomingMessage, MessagePlatform, Photo,
    Update, UpdateKind, VoiceMemo,
};
use gateway_support::{ALLOWED_CHAT, FakeDriver, FakePlatform, FakeTranscriber, Sent};

const WAIT: Duration = Duration::from_secs(5);
const RETRY: Duration = Duration::from_millis(10);
const OUTSIDER_CHAT: i64 = 9;

struct SharedPlatform(Arc<FakePlatform>);

impl MessagePlatform for SharedPlatform {
    fn send_text(&self, chat: ChatId, text: &str) -> Result<(), GatewayError> {
        self.0.send_text(chat, text)
    }

    fn send_photo(&self, chat: ChatId, photo: &Photo) -> Result<(), GatewayError> {
        self.0.send_photo(chat, photo)
    }

    fn send_buttons(&self, chat: ChatId, text: &str, b: &[Button]) -> Result<(), GatewayError> {
        self.0.send_buttons(chat, text, b)
    }

    fn poll_updates(&self, offset: Option<i64>) -> Result<Vec<Update>, GatewayError> {
        self.0.poll_updates(offset)
    }

    fn fetch_voice(&self, voice: &VoiceMemo) -> Result<String, GatewayError> {
        self.0.fetch_voice(voice)
    }

    fn answer_callback(&self, callback_id: &str) -> Result<(), GatewayError> {
        self.0.answer_callback(callback_id)
    }
}

struct FailingPlatform;

impl MessagePlatform for FailingPlatform {
    fn send_text(&self, _: ChatId, _: &str) -> Result<(), GatewayError> {
        Ok(())
    }

    fn send_photo(&self, _: ChatId, _: &Photo) -> Result<(), GatewayError> {
        Ok(())
    }

    fn send_buttons(&self, _: ChatId, _: &str, _: &[Button]) -> Result<(), GatewayError> {
        Ok(())
    }

    fn poll_updates(&self, _: Option<i64>) -> Result<Vec<Update>, GatewayError> {
        Err(GatewayError("offline".into()))
    }

    fn fetch_voice(&self, _: &VoiceMemo) -> Result<String, GatewayError> {
        Err(GatewayError("offline".into()))
    }

    fn answer_callback(&self, _: &str) -> Result<(), GatewayError> {
        Ok(())
    }
}

fn text_update(id: i64, chat: i64, text: &str) -> Update {
    Update {
        id,
        kind: UpdateKind::Message(IncomingMessage {
            chat: ChatId(chat),
            text: text.into(),
        }),
    }
}

fn gateway_over(platform: impl MessagePlatform + 'static) -> Gateway<impl MessagePlatform> {
    Gateway::new(
        platform,
        ChatAllowlist::new([ALLOWED_CHAT]),
        Arc::new(FakeTranscriber(Ok(String::new()))),
        Arc::new(agentic_core::gateway::GateApprovals::default()),
    )
}

#[test]
fn poll_loop_forwards_only_allowlisted_messages_until_stopped() {
    let platform = FakePlatform::default();
    *platform.updates.lock().unwrap() = vec![
        text_update(1, OUTSIDER_CHAT, "bukan aku"),
        text_update(2, ALLOWED_CHAT, "halo"),
    ];
    let gateway = gateway_over(platform);
    let (sink, inbox) = channel();
    let stop = Arc::new(AtomicBool::new(false));
    let report: StatusReport = Arc::new(|_| {});
    let context = PollContext {
        stop: stop.clone(),
        sink,
        report,
        retry_delay: RETRY,
    };
    let worker = std::thread::spawn(move || poll_loop(&gateway, &context));
    let first = inbox.recv_timeout(WAIT).unwrap();
    stop.store(true, std::sync::atomic::Ordering::SeqCst);
    worker.join().unwrap();
    assert_eq!(first.text, "halo");
    assert!(inbox.try_recv().is_err());
}

#[test]
fn poll_loop_reports_an_error_once_and_stops_on_request() {
    let gateway = gateway_over(FailingPlatform);
    let (sink, _inbox) = channel();
    let stop = Arc::new(AtomicBool::new(false));
    let reports = Arc::new(Mutex::new(Vec::new()));
    let log = reports.clone();
    let report: StatusReport = Arc::new(move |error| {
        log.lock().unwrap().push(error.map(str::to_string));
    });
    let context = PollContext {
        stop: stop.clone(),
        sink,
        report,
        retry_delay: RETRY,
    };
    let worker = std::thread::spawn(move || poll_loop(&gateway, &context));
    std::thread::sleep(Duration::from_millis(120));
    stop.store(true, std::sync::atomic::Ordering::SeqCst);
    worker.join().unwrap();
    assert_eq!(*reports.lock().unwrap(), vec![Some("offline".to_string())]);
}

#[test]
fn service_routes_a_message_to_the_agent_and_answers() {
    let platform = Arc::new(FakePlatform::default());
    *platform.updates.lock().unwrap() = vec![text_update(1, ALLOWED_CHAT, "cek")];
    let driver = Arc::new(FakeDriver::default());
    driver.set_answer("selesai");
    let handle = spawn_service(ServiceParts {
        platform: SharedPlatform(platform.clone()),
        allowlist: ChatAllowlist::new([ALLOWED_CHAT]),
        transcriber: Arc::new(FakeTranscriber(Ok(String::new()))),
        driver: driver.clone(),
        report: Arc::new(|_| {}),
        retry_delay: RETRY,
    });
    let expected = Sent::Text(ALLOWED_CHAT, "selesai".into());
    let deadline = std::time::Instant::now() + WAIT;
    while !platform.sent().contains(&expected) && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    handle.stop();
    assert!(platform.sent().contains(&expected));
    assert_eq!(driver.submitted(), vec!["cek".to_string()]);
    assert!(handle.is_stopped());
}
