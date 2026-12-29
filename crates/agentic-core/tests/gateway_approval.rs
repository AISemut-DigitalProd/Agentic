mod gateway_support;

use std::sync::Arc;

use agentic_core::approval::{ConsentRequest, Grants, Risk};
use agentic_core::gateway::{
    ApprovalResolver, ButtonCallback, ChatAllowlist, ChatId, GateApprovals, Gateway,
    ParentalResolver, Update, UpdateKind, send_approval_request,
};
use agentic_core::parental::{
    ApprovalQueue, ApprovalStatus, ChildGate, ProfileStore, SECS_PER_DAY,
    request_outside_allow_list,
};
use agentic_core::settings::AppPaths;
use gateway_support::{ALLOWED_CHAT, FakePlatform, FakeTranscriber, Sent};

const PIN: &str = "4827";
const NOW: u64 = 5 * SECS_PER_DAY + 10 * 3600;
const TTL: u64 = 900;
const APPROVAL_DETAIL: &str = "purchase_item (shop.example)";
const OTHER_CHAT: i64 = 2002;

fn consent() -> ConsentRequest {
    ConsentRequest {
        risk: Risk::External,
        tool: "purchase_item".into(),
        host: "shop.example".into(),
    }
}

fn callback(data: &str) -> Update {
    Update {
        id: 1,
        kind: UpdateKind::Callback(ButtonCallback {
            chat: ChatId(ALLOWED_CHAT),
            callback_id: "cb".into(),
            data: data.into(),
        }),
    }
}

fn gateway_with(resolver: Arc<dyn ApprovalResolver>) -> Gateway<FakePlatform> {
    Gateway::new(
        FakePlatform::default(),
        ChatAllowlist::new([ALLOWED_CHAT]),
        Arc::new(FakeTranscriber(Ok(String::new()))),
        resolver,
    )
}

#[test]
fn request_shows_setuju_and_tolak_buttons() {
    let platform = FakePlatform::default();
    send_approval_request(&platform, ChatId(ALLOWED_CHAT), 7, "Beli barang").unwrap();
    let Sent::Buttons(_, text, buttons) = &platform.sent()[0] else {
        panic!("expected buttons");
    };
    assert_eq!(text, "Beli barang");
    assert_eq!(buttons[0].label, "Setuju");
    assert_eq!(buttons[0].data, "approve:7");
    assert_eq!(buttons[1].label, "Tolak");
    assert_eq!(buttons[1].data, "deny:7");
}

#[test]
fn approve_callback_grants_allow_once() {
    let approvals = Arc::new(GateApprovals::default());
    let gateway = gateway_with(approvals.clone());
    let id = approvals
        .request(
            gateway.platform(),
            ChatId(ALLOWED_CHAT),
            consent(),
            APPROVAL_DETAIL,
        )
        .unwrap();
    gateway.handle(callback(&format!("approve:{id}")));
    let mut grants = Grants::default();
    assert!(approvals.apply(id, &mut grants));
    assert_eq!(
        grants.allow_once,
        Some(("purchase_item".into(), "shop.example".into()))
    );
}

#[test]
fn deny_callback_grants_nothing() {
    let approvals = Arc::new(GateApprovals::default());
    let gateway = gateway_with(approvals.clone());
    let id = approvals
        .request(
            gateway.platform(),
            ChatId(ALLOWED_CHAT),
            consent(),
            APPROVAL_DETAIL,
        )
        .unwrap();
    gateway.handle(callback(&format!("deny:{id}")));
    let mut grants = Grants::default();
    assert!(!approvals.apply(id, &mut grants));
    assert!(approvals.was_denied(id));
    assert!(grants.allow_once.is_none());
}

#[test]
fn stale_callback_gets_a_reply() {
    let gateway = gateway_with(Arc::new(GateApprovals::default()));
    gateway.handle(callback("approve:99"));
    assert!(
        gateway
            .platform()
            .sent()
            .iter()
            .any(|sent| matches!(sent, Sent::Text(..)))
    );
}

#[test]
fn parental_approval_resolves_through_callback() {
    let root = tempfile::tempdir().unwrap();
    let profiles = ProfileStore::open(&AppPaths::at(root.path()));
    profiles.set_initial_pin(PIN).unwrap();
    let session = profiles.verify_for_session(PIN, NOW).unwrap();
    let queue = ApprovalQueue::in_dir(root.path());
    let ChildGate::Wait { request_id } =
        request_outside_allow_list(&queue, "new.example", TTL, NOW).unwrap()
    else {
        panic!("must wait");
    };
    let resolver = ParentalResolver::new(ApprovalQueue::in_dir(root.path()), session, || NOW);
    gateway_with(Arc::new(resolver)).handle(callback(&format!("approve:{request_id}")));
    assert_eq!(
        queue.status(request_id, NOW),
        Some(ApprovalStatus::Approved)
    );
}

#[test]
fn approval_from_another_chat_is_ignored() {
    let approvals = Arc::new(GateApprovals::default());
    let gateway = gateway_with(approvals.clone());
    let id = approvals
        .request(
            gateway.platform(),
            ChatId(ALLOWED_CHAT),
            consent(),
            APPROVAL_DETAIL,
        )
        .unwrap();
    assert!(!approvals.resolve(ChatId(OTHER_CHAT), id, true));
    assert!(!approvals.apply(id, &mut Grants::default()));
    assert!(approvals.resolve(ChatId(ALLOWED_CHAT), id, true));
}
