use agentic_core::gateway::telegram::parse_updates;
use agentic_core::gateway::{ChatId, UpdateKind};
use serde_json::json;

#[test]
fn parses_text_voice_and_callback_updates() {
    let response = json!({ "ok": true, "result": [
        { "update_id": 10, "message": { "chat": { "id": 5 }, "text": "halo" } },
        { "update_id": 11, "message": { "chat": { "id": 5 }, "voice": { "file_id": "f1", "duration": 4 } } },
        { "update_id": 12, "callback_query": { "id": "cb1", "data": "approve:3", "message": { "chat": { "id": 5 } } } },
        { "update_id": 13, "message": { "chat": { "id": 5 }, "sticker": {} } }
    ]});
    let updates = parse_updates(&response);
    assert_eq!(updates.len(), 3);
    assert_eq!(updates[0].id, 10);
    assert!(matches!(&updates[0].kind, UpdateKind::Message(message) if message.text == "halo"));
    assert!(
        matches!(&updates[1].kind, UpdateKind::Voice(voice) if voice.file_id == "f1" && voice.duration_secs == 4)
    );
    assert!(
        matches!(&updates[2].kind, UpdateKind::Callback(callback) if callback.data == "approve:3")
    );
    assert_eq!(updates[2].chat(), ChatId(5));
}

#[test]
fn malformed_response_yields_no_updates() {
    assert!(parse_updates(&json!({ "ok": false })).is_empty());
}
