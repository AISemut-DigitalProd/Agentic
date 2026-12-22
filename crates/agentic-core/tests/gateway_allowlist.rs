mod gateway_support;

use std::sync::{Arc, Mutex};

use agentic_core::gateway::{
    ChatAllowlist, ChatId, GateApprovals, Gateway, IncomingMessage, Update, UpdateKind,
};
use gateway_support::{ALLOWED_CHAT, FakePlatform, FakeTranscriber};

const STRANGER_CHAT: i64 = 2002;

fn text_from(chat: i64, id: i64) -> Update {
    Update {
        id,
        kind: UpdateKind::Message(IncomingMessage {
            chat: ChatId(chat),
            text: "tes".into(),
        }),
    }
}

#[test]
fn csv_parsing_skips_invalid_entries() {
    let allowlist = ChatAllowlist::from_csv("1001, x, -5");
    assert!(allowlist.allows(ChatId(1001)));
    assert!(allowlist.allows(ChatId(-5)));
    assert!(!allowlist.allows(ChatId(7)));
}

#[test]
fn unknown_chat_is_ignored_and_known_chat_passes() {
    let platform = FakePlatform {
        updates: Mutex::new(vec![
            text_from(STRANGER_CHAT, 1),
            text_from(ALLOWED_CHAT, 2),
        ]),
        ..FakePlatform::default()
    };
    let gateway = Gateway::new(
        platform,
        ChatAllowlist::new([ALLOWED_CHAT]),
        Arc::new(FakeTranscriber(Ok(String::new()))),
        Arc::new(GateApprovals::default()),
    );
    let batch = gateway.poll_once(None).unwrap();
    assert_eq!(batch.messages.len(), 1);
    assert_eq!(batch.messages[0].chat, ChatId(ALLOWED_CHAT));
    assert_eq!(batch.next_offset, Some(3));
    assert!(gateway.platform().sent().is_empty());
}
