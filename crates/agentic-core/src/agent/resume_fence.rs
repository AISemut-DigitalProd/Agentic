use serde_json::Value;

use crate::safety::fence_untrusted_content;

const TOOL_ROLE: &str = "tool";
const RESUMED_LABEL: &str = "resumed_history";
const FENCE_OPEN: &str = "<untrusted_";

pub fn fence_resumed_history(messages: &mut [Value]) {
    for message in messages
        .iter_mut()
        .filter(|message| message["role"].as_str() == Some(TOOL_ROLE))
    {
        let Some(content) = message["content"].as_str() else {
            continue;
        };
        if content.starts_with(FENCE_OPEN) {
            continue;
        }
        message["content"] = fence_untrusted_content(RESUMED_LABEL, content).into();
    }
}
