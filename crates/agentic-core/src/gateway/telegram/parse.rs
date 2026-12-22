use serde_json::Value;

use crate::gateway::types::{
    ButtonCallback, ChatId, IncomingMessage, Update, UpdateKind, VoiceMemo,
};

pub fn parse_updates(response: &Value) -> Vec<Update> {
    let Some(items) = response["result"].as_array() else {
        return Vec::new();
    };
    items.iter().filter_map(parse_update).collect()
}

fn parse_update(item: &Value) -> Option<Update> {
    let id = item["update_id"].as_i64()?;
    let kind = if item["callback_query"].is_object() {
        parse_callback(&item["callback_query"])?
    } else {
        parse_message(&item["message"])?
    };
    Some(Update { id, kind })
}

fn parse_callback(query: &Value) -> Option<UpdateKind> {
    Some(UpdateKind::Callback(ButtonCallback {
        chat: ChatId(query["message"]["chat"]["id"].as_i64()?),
        callback_id: query["id"].as_str()?.to_string(),
        data: query["data"].as_str()?.to_string(),
    }))
}

fn parse_message(message: &Value) -> Option<UpdateKind> {
    let chat = ChatId(message["chat"]["id"].as_i64()?);
    if let Some(text) = message["text"].as_str() {
        return Some(UpdateKind::Message(IncomingMessage {
            chat,
            text: text.to_string(),
        }));
    }
    let voice = &message["voice"];
    Some(UpdateKind::Voice(VoiceMemo {
        chat,
        file_id: voice["file_id"].as_str()?.to_string(),
        duration_secs: voice["duration"].as_u64().unwrap_or_default() as u32,
    }))
}
