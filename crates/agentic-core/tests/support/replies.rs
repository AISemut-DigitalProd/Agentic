#![allow(dead_code)]

use agentic_core::llm::{ChatReply, ToolCall};
use serde_json::{Value, json};

pub const MODEL_LABEL: &str = "Qwen";

pub fn reply_with_call(name: &str, arguments: Value) -> ChatReply {
    reply_with_calls(&[name]).with_arguments(arguments)
}

pub fn reply_with_calls(names: &[&str]) -> ChatReply {
    ChatReply {
        tool_calls: names
            .iter()
            .enumerate()
            .map(|(index, name)| ToolCall {
                id: format!("call_{index}"),
                name: (*name).to_string(),
                arguments: json!({}),
            })
            .collect(),
        model: MODEL_LABEL.into(),
        used_native_tools: true,
        input_tokens: 10,
        output_tokens: 2,
        ..Default::default()
    }
}

pub fn text_reply(content: &str) -> ChatReply {
    ChatReply {
        content: content.into(),
        model: MODEL_LABEL.into(),
        ..Default::default()
    }
}

trait WithArguments {
    fn with_arguments(self, arguments: Value) -> Self;
}

impl WithArguments for ChatReply {
    fn with_arguments(mut self, arguments: Value) -> Self {
        self.tool_calls[0].arguments = arguments;
        self
    }
}
