use serde_json::{Value, json};

use crate::gateway::types::{Button, ChatId, Photo};

pub const POLL_TIMEOUT_SECS: u32 = 25;

pub fn send_text_payload(chat: ChatId, text: &str) -> Value {
    json!({ "chat_id": chat.0, "text": text })
}

pub fn send_photo_payload(chat: ChatId, photo: &Photo) -> Value {
    json!({ "chat_id": chat.0, "photo": photo.source, "caption": photo.caption })
}

pub fn send_buttons_payload(chat: ChatId, text: &str, buttons: &[Button]) -> Value {
    let row: Vec<Value> = buttons
        .iter()
        .map(|button| json!({ "text": button.label, "callback_data": button.data }))
        .collect();
    json!({
        "chat_id": chat.0,
        "text": text,
        "reply_markup": { "inline_keyboard": [row] },
    })
}

pub fn get_updates_payload(offset: Option<i64>) -> Value {
    let mut payload = json!({
        "timeout": POLL_TIMEOUT_SECS,
        "allowed_updates": ["message", "callback_query"],
    });
    if let Some(offset) = offset {
        payload["offset"] = json!(offset);
    }
    payload
}

pub fn get_file_payload(file_id: &str) -> Value {
    json!({ "file_id": file_id })
}

pub fn answer_callback_payload(callback_id: &str) -> Value {
    json!({ "callback_query_id": callback_id })
}
