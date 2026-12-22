use serde_json::{Value, json};

use crate::http::CONNECTION_CLOSE;
use crate::openai::ASSISTANT_ROLE;

pub const CHUNK_OBJECT: &str = "chat.completion.chunk";
pub const DONE_EVENT: &str = "data: [DONE]\n\n";
pub const EVENT_STREAM: &str = "text/event-stream";
const EVENT_PREFIX: &str = "data: ";
const EVENT_END: &str = "\n\n";
const NO_CACHE: &str = "no-cache";

fn chunk(completion: &Value, delta: Value, finish_reason: Value) -> String {
    let body = json!({
        "id": completion["id"],
        "object": CHUNK_OBJECT,
        "created": completion["created"],
        "model": completion["model"],
        "choices": [{"index": 0, "delta": delta, "finish_reason": finish_reason}]
    });
    format!("{EVENT_PREFIX}{body}{EVENT_END}")
}

pub fn stream_events(completion: &Value) -> String {
    let choice = &completion["choices"][0];
    let content = choice["message"]["content"].clone();
    let role = json!({"role": ASSISTANT_ROLE});
    let text = json!({"content": content});
    let finish = choice["finish_reason"].clone();
    let events = [
        chunk(completion, role, Value::Null),
        chunk(completion, text, Value::Null),
        chunk(completion, json!({}), finish),
    ];
    format!("{}{DONE_EVENT}", events.concat())
}

pub fn render_stream(status: u16, reason: &str, completion: &Value) -> String {
    format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {EVENT_STREAM}\r\nCache-Control: {NO_CACHE}\r\nConnection: {CONNECTION_CLOSE}\r\n\r\n{}",
        stream_events(completion)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::openai::completion_response;

    fn parsed_events(text: &str) -> Vec<Value> {
        text.split(EVENT_END)
            .filter_map(|event| event.strip_prefix(EVENT_PREFIX))
            .filter_map(|data| serde_json::from_str(data).ok())
            .collect()
    }

    #[test]
    fn emits_role_content_finish_then_done() {
        let completion = completion_response(&json!({}), "hello", "chatcmpl-1", 7);
        let text = stream_events(&completion);
        assert!(text.ends_with(DONE_EVENT));
        let events = parsed_events(&text);
        assert_eq!(events.len(), 3);
        assert_eq!(events[0]["object"], CHUNK_OBJECT);
        assert_eq!(events[0]["choices"][0]["delta"]["role"], ASSISTANT_ROLE);
        assert_eq!(events[1]["choices"][0]["delta"]["content"], "hello");
        assert_eq!(events[2]["choices"][0]["finish_reason"], "stop");
        assert_eq!(events[2]["id"], "chatcmpl-1");
    }

    #[test]
    fn stream_head_declares_event_stream() {
        let completion = completion_response(&json!({}), "x", "id", 1);
        let text = render_stream(200, "OK", &completion);
        assert!(text.starts_with("HTTP/1.1 200 OK"));
        assert!(text.contains("Content-Type: text/event-stream"));
        assert!(text.contains("Connection: close"));
    }
}
