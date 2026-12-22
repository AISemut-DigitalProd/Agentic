use std::sync::Mutex;

use agentic_core::gateway::telegram::{
    HttpTransport, TelegramPlatform, answer_callback_payload, get_updates_payload,
    send_buttons_payload, send_photo_payload, send_text_payload,
};
use agentic_core::gateway::{Button, ChatId, MessagePlatform, Photo};
use serde_json::{Value, json};

const CHAT: ChatId = ChatId(42);

#[derive(Default)]
struct RecordingTransport {
    calls: Mutex<Vec<(String, Value)>>,
}

impl HttpTransport for &RecordingTransport {
    fn post_json(&self, method: &str, body: &Value) -> Result<Value, String> {
        self.calls
            .lock()
            .unwrap()
            .push((method.into(), body.clone()));
        Ok(json!({ "ok": true, "result": [] }))
    }

    fn download(&self, _remote_path: &str) -> Result<String, String> {
        Err("unused".into())
    }
}

#[test]
fn text_payload_has_chat_and_text() {
    assert_eq!(
        send_text_payload(CHAT, "halo"),
        json!({ "chat_id": 42, "text": "halo" })
    );
}

#[test]
fn photo_payload_carries_caption() {
    let photo = Photo {
        source: "file-id".into(),
        caption: "Langkah 2 selesai".into(),
    };
    assert_eq!(
        send_photo_payload(CHAT, &photo),
        json!({ "chat_id": 42, "photo": "file-id", "caption": "Langkah 2 selesai" })
    );
}

#[test]
fn buttons_payload_builds_inline_keyboard() {
    let buttons = [
        Button {
            label: "Setuju".into(),
            data: "approve:1".into(),
        },
        Button {
            label: "Tolak".into(),
            data: "deny:1".into(),
        },
    ];
    let payload = send_buttons_payload(CHAT, "Izinkan?", &buttons);
    let row = &payload["reply_markup"]["inline_keyboard"][0];
    assert_eq!(
        row[0],
        json!({ "text": "Setuju", "callback_data": "approve:1" })
    );
    assert_eq!(
        row[1],
        json!({ "text": "Tolak", "callback_data": "deny:1" })
    );
}

#[test]
fn updates_payload_includes_offset_only_when_given() {
    assert!(get_updates_payload(None).get("offset").is_none());
    assert_eq!(get_updates_payload(Some(9))["offset"], 9);
}

#[test]
fn answer_payload_names_callback() {
    assert_eq!(
        answer_callback_payload("cb"),
        json!({ "callback_query_id": "cb" })
    );
}

#[test]
fn platform_calls_matching_bot_api_methods() {
    let transport = RecordingTransport::default();
    let platform = TelegramPlatform::new(&transport);
    let photo = Photo {
        source: "s".into(),
        caption: "c".into(),
    };
    platform.send_text(CHAT, "a").unwrap();
    platform.send_photo(CHAT, &photo).unwrap();
    platform.send_buttons(CHAT, "t", &[]).unwrap();
    platform.answer_callback("cb").unwrap();
    platform.poll_updates(None).unwrap();
    let methods: Vec<String> = transport
        .calls
        .lock()
        .unwrap()
        .iter()
        .map(|call| call.0.clone())
        .collect();
    assert_eq!(
        methods,
        [
            "sendMessage",
            "sendPhoto",
            "sendMessage",
            "answerCallbackQuery",
            "getUpdates"
        ]
    );
}
