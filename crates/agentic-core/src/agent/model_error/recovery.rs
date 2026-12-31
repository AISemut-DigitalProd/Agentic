use serde_json::Value;

const CONTENT_KEY: &str = "content";
const TYPE_KEY: &str = "type";
const IMAGE_PART_TYPE: &str = "image_url";
const TEXT_PART_TYPE: &str = "text";
const TEXT_KEY: &str = "text";
const IMAGE_REMOVED_NOTE: &str = "[image removed because the request was too large]";
const REASONING_KEYS: [&str; 4] = [
    "reasoning_content",
    "reasoning",
    "reasoning_details",
    "thinking_blocks",
];
const REASONING_PART_TYPES: [&str; 3] = ["thinking", "redacted_thinking", "reasoning"];

pub fn drop_images(messages: &mut [Value]) -> bool {
    let mut changed = false;
    for message in messages {
        changed |= replace_image_parts(message);
    }
    changed
}

pub fn strip_reasoning(messages: &mut [Value]) -> bool {
    let mut changed = false;
    for message in messages {
        changed |= remove_reasoning_keys(message);
        changed |= remove_reasoning_parts(message);
    }
    changed
}

fn replace_image_parts(message: &mut Value) -> bool {
    let Some(parts) = message[CONTENT_KEY].as_array_mut() else {
        return false;
    };
    let before = parts.len();
    parts.retain(|part| !is_image_part(part));
    if parts.len() == before {
        return false;
    }
    parts.push(serde_json::json!({TYPE_KEY: TEXT_PART_TYPE, TEXT_KEY: IMAGE_REMOVED_NOTE}));
    true
}

fn is_image_part(part: &Value) -> bool {
    part[TYPE_KEY] == IMAGE_PART_TYPE || part.get(IMAGE_PART_TYPE).is_some()
}

fn remove_reasoning_keys(message: &mut Value) -> bool {
    let Some(object) = message.as_object_mut() else {
        return false;
    };
    let mut removed = false;
    for key in REASONING_KEYS {
        removed |= object.remove(key).is_some();
    }
    removed
}

fn remove_reasoning_parts(message: &mut Value) -> bool {
    let Some(parts) = message[CONTENT_KEY].as_array_mut() else {
        return false;
    };
    let before = parts.len();
    parts.retain(|part| {
        !part[TYPE_KEY]
            .as_str()
            .is_some_and(|kind| REASONING_PART_TYPES.contains(&kind))
    });
    parts.len() != before
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn drop_images_keeps_text_and_leaves_a_note() {
        let mut messages = vec![json!({"role": "user", "content": [
            {"type": "text", "text": "look"},
            {"type": "image_url", "image_url": {"url": "data:image/png;base64,AAAA"}},
        ]})];
        assert!(drop_images(&mut messages));
        let joined = messages[0].to_string();
        assert!(!joined.contains("data:image"));
        assert!(joined.contains("look") && joined.contains(IMAGE_REMOVED_NOTE));
        assert!(!drop_images(&mut messages));
    }

    #[test]
    fn strip_reasoning_removes_keys_and_thinking_parts() {
        let mut messages = vec![
            json!({"role": "assistant", "content": "hi", "reasoning_content": "secret"}),
            json!({"role": "assistant", "content": [
                {"type": "thinking", "thinking": "x", "signature": "bad"},
                {"type": "text", "text": "answer"},
            ]}),
        ];
        assert!(strip_reasoning(&mut messages));
        let joined = serde_json::to_string(&messages).unwrap();
        assert!(!joined.contains("secret") && !joined.contains("signature"));
        assert!(joined.contains("answer"));
        assert!(!strip_reasoning(&mut messages));
    }
}
