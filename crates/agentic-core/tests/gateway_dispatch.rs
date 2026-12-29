mod gateway_support;

use std::sync::Arc;

use agentic_core::approval::{ConsentRequest, Risk};
use agentic_core::gateway::service::{BUSY_REPLY, Dispatcher, GateRequest, RunStatus, Submission};
use agentic_core::gateway::{
    ButtonCallback, ChatAllowlist, ChatId, GateApprovals, Gateway, IncomingMessage, Update,
    UpdateKind,
};
use gateway_support::{ALLOWED_CHAT, FakeDriver, FakePlatform, FakeTranscriber, Sent};

const FIRST_DETAIL: &str = "purchase_item: {\"item\": \"buku\"}";
const SECOND_DETAIL: &str = "purchase_item: {\"item\": \"laptop\"}";

struct Rig {
    dispatcher: Dispatcher<FakePlatform>,
    gateway: Arc<Gateway<FakePlatform>>,
    driver: Arc<FakeDriver>,
}

fn rig() -> Rig {
    let approvals = Arc::new(GateApprovals::default());
    let gateway = Arc::new(Gateway::new(
        FakePlatform::default(),
        ChatAllowlist::new([ALLOWED_CHAT]),
        Arc::new(FakeTranscriber(Ok(String::new()))),
        approvals.clone(),
    ));
    let driver = Arc::new(FakeDriver::default());
    let dispatcher = Dispatcher::new(gateway.clone(), driver.clone(), approvals);
    Rig {
        dispatcher,
        gateway,
        driver,
    }
}

fn message(text: &str) -> IncomingMessage {
    IncomingMessage {
        chat: ChatId(ALLOWED_CHAT),
        text: text.into(),
    }
}

fn approval(detail: &str) -> RunStatus {
    RunStatus::Approval(GateRequest {
        consent: ConsentRequest {
            risk: Risk::External,
            tool: "purchase_item".into(),
            host: "shop.example".into(),
        },
        detail: detail.into(),
    })
}

fn button_texts(rig: &Rig) -> Vec<String> {
    rig.gateway
        .platform()
        .sent()
        .into_iter()
        .filter_map(|sent| match sent {
            Sent::Buttons(_, text, _) => Some(text),
            _ => None,
        })
        .collect()
}

fn press(rig: &Rig, data: &str) {
    rig.gateway.handle(Update {
        id: 1,
        kind: UpdateKind::Callback(ButtonCallback {
            chat: ChatId(ALLOWED_CHAT),
            callback_id: "cb".into(),
            data: data.into(),
        }),
    });
}

fn texts(rig: &Rig) -> Vec<String> {
    rig.gateway
        .platform()
        .sent()
        .into_iter()
        .filter_map(|sent| match sent {
            Sent::Text(_, text) => Some(text),
            _ => None,
        })
        .collect()
}

#[test]
fn message_starts_a_run_and_the_answer_is_sent_back() {
    let mut rig = rig();
    rig.dispatcher.ingest(message("cek harga"));
    assert_eq!(rig.driver.submitted(), vec!["cek harga".to_string()]);
    rig.driver.set_status(RunStatus::Working);
    rig.dispatcher.drive();
    assert!(texts(&rig).is_empty());
    rig.driver.set_status(RunStatus::Idle);
    rig.driver.set_answer("Harganya 10 ribu");
    rig.dispatcher.drive();
    rig.dispatcher.drive();
    assert_eq!(texts(&rig), vec!["Harganya 10 ribu".to_string()]);
}

#[test]
fn busy_agent_gets_a_busy_reply() {
    let mut rig = rig();
    *rig.driver.submission.lock().unwrap() = Submission::Rejected;
    rig.dispatcher.ingest(message("halo"));
    assert_eq!(texts(&rig), vec![BUSY_REPLY.to_string()]);
}

#[test]
fn approval_is_requested_once_and_approved_from_the_button() {
    let mut rig = rig();
    rig.dispatcher.ingest(message("beli"));
    rig.driver.set_status(approval(FIRST_DETAIL));
    rig.dispatcher.drive();
    rig.dispatcher.drive();
    let buttons = button_texts(&rig);
    assert_eq!(buttons.len(), 1);
    assert!(buttons[0].contains(FIRST_DETAIL));
    assert!(rig.driver.decisions().is_empty());
    press(&rig, "approve:1");
    rig.dispatcher.drive();
    assert_eq!(rig.driver.decisions(), vec![true]);
    rig.driver.set_status(RunStatus::Working);
    rig.dispatcher.drive();
    rig.dispatcher.drive();
    assert_eq!(rig.driver.decisions(), vec![true]);
}

#[test]
fn approval_for_a_replaced_action_is_asked_again() {
    let mut rig = rig();
    rig.dispatcher.ingest(message("beli"));
    rig.driver.set_status(approval(FIRST_DETAIL));
    rig.dispatcher.drive();
    rig.driver.set_status(approval(SECOND_DETAIL));
    press(&rig, "approve:1");
    rig.dispatcher.drive();
    assert!(rig.driver.decisions().is_empty());
    assert_eq!(button_texts(&rig).len(), 2);
    press(&rig, "approve:2");
    rig.dispatcher.drive();
    assert_eq!(rig.driver.decisions(), vec![true]);
}

#[test]
fn denied_button_denies_the_run() {
    let mut rig = rig();
    rig.dispatcher.ingest(message("beli"));
    rig.driver.set_status(approval(FIRST_DETAIL));
    rig.dispatcher.drive();
    press(&rig, "deny:1");
    rig.dispatcher.drive();
    assert_eq!(rig.driver.decisions(), vec![false]);
}

#[test]
fn questions_are_forwarded_once() {
    let mut rig = rig();
    rig.dispatcher.ingest(message("pesan tiket"));
    rig.driver
        .set_status(RunStatus::Question("Tanggal berapa?".into()));
    rig.dispatcher.drive();
    rig.dispatcher.drive();
    assert_eq!(texts(&rig), vec!["Tanggal berapa?".to_string()]);
}

#[test]
fn nothing_is_sent_before_any_chat_wrote() {
    let mut rig = rig();
    rig.driver.set_answer("tidak relevan");
    rig.dispatcher.drive();
    assert!(texts(&rig).is_empty());
}
