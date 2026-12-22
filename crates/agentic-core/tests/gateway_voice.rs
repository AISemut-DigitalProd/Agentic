mod gateway_support;

use std::sync::Arc;

use agentic_core::gateway::{
    ChatAllowlist, ChatId, GateApprovals, Gateway, Update, UpdateKind, VoiceMemo,
};
use gateway_support::{ALLOWED_CHAT, FakePlatform, FakeTranscriber, Sent};

fn voice_update() -> Update {
    Update {
        id: 1,
        kind: UpdateKind::Voice(VoiceMemo {
            chat: ChatId(ALLOWED_CHAT),
            file_id: "f".into(),
            duration_secs: 3,
        }),
    }
}

fn gateway(result: Result<String, String>) -> Gateway<FakePlatform> {
    Gateway::new(
        FakePlatform::default(),
        ChatAllowlist::new([ALLOWED_CHAT]),
        Arc::new(FakeTranscriber(result)),
        Arc::new(GateApprovals::default()),
    )
}

#[test]
fn voice_memo_becomes_transcribed_message() {
    let message = gateway(Ok("buka kalender".into()))
        .handle(voice_update())
        .unwrap();
    assert_eq!(message.text, "buka kalender");
    assert_eq!(message.chat, ChatId(ALLOWED_CHAT));
}

#[test]
fn failed_transcription_replies_and_yields_nothing() {
    let gateway = gateway(Err("rusak".into()));
    assert!(gateway.handle(voice_update()).is_none());
    assert!(matches!(
        gateway.platform().sent()[0],
        Sent::Text(ALLOWED_CHAT, _)
    ));
}
