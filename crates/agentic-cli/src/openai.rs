use serde_json::{Value, json};

pub const COMPLETION_OBJECT: &str = "chat.completion";
pub const DEFAULT_MODEL: &str = "agentic";
pub const ASSISTANT_ROLE: &str = "assistant";
pub const USER_ROLE: &str = "user";
pub const FINISH_STOP: &str = "stop";
pub const MISSING_MESSAGES: &str = "messages must be a non-empty array";
pub const NO_USER_MESSAGE: &str = "no user message with text content found";

pub fn message_text(message: &Value) -> String {
    match &message["content"] {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

pub fn task_from_request(request: &Value) -> Result<String, String> {
    let messages = request["messages"]
        .as_array()
        .filter(|items| !items.is_empty())
        .ok_or(MISSING_MESSAGES)?;
    let last_user = messages
        .iter()
        .rev()
        .find(|message| message["role"] == USER_ROLE)
        .map(message_text)
        .filter(|text| !text.trim().is_empty())
        .ok_or(NO_USER_MESSAGE)?;
    Ok(last_user)
}

pub fn completion_response(request: &Value, reply: &str, id: &str, created: u64) -> Value {
    let model = request["model"].as_str().unwrap_or(DEFAULT_MODEL);
    json!({
        "id": id,
        "object": COMPLETION_OBJECT,
        "created": created,
        "model": model,
        "choices": [{
            "index": 0,
            "message": {"role": ASSISTANT_ROLE, "content": reply},
            "finish_reason": FINISH_STOP
        }],
        "usage": {"prompt_tokens": 0, "completion_tokens": 0, "total_tokens": 0}
    })
}

pub fn error_body(message: &str, kind: &str) -> Value {
    json!({"error": {"message": message, "type": kind}})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_last_user_message() {
        let request = json!({"messages": [
            {"role": "user", "content": "first"},
            {"role": "assistant", "content": "ok"},
            {"role": "user", "content": "second"}
        ]});
        assert_eq!(task_from_request(&request).unwrap(), "second");
    }

    #[test]
    fn joins_text_parts() {
        let request = json!({"messages": [{"role": "user", "content": [
            {"type": "text", "text": "a"}, {"type": "image_url"}, {"type": "text", "text": "b"}
        ]}]});
        assert_eq!(task_from_request(&request).unwrap(), "a\nb");
    }

    #[test]
    fn rejects_bad_requests() {
        assert_eq!(
            task_from_request(&json!({})),
            Err(MISSING_MESSAGES.to_string())
        );
        assert_eq!(
            task_from_request(&json!({"messages": []})),
            Err(MISSING_MESSAGES.to_string())
        );
        let system_only = json!({"messages": [{"role": "system", "content": "x"}]});
        assert_eq!(
            task_from_request(&system_only),
            Err(NO_USER_MESSAGE.to_string())
        );
    }

    #[test]
    fn response_has_openai_shape() {
        let body = completion_response(&json!({"model": "m"}), "hi", "chatcmpl-1", 5);
        assert_eq!(body["object"], COMPLETION_OBJECT);
        assert_eq!(body["model"], "m");
        assert_eq!(body["choices"][0]["message"]["content"], "hi");
        assert_eq!(body["choices"][0]["finish_reason"], FINISH_STOP);
        let defaulted = completion_response(&json!({}), "hi", "x", 0);
        assert_eq!(defaulted["model"], DEFAULT_MODEL);
    }
}
