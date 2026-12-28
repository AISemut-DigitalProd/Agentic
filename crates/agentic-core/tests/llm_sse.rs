use agentic_core::llm::{
    Chunk, ErrorKind, INVALID_ARGUMENTS_KEY, ModelSpec, SseAccumulator, ToolCall, build_payload,
    parse_message_tool_calls,
};
use serde_json::json;

#[test]
fn payload_adds_tools_only_when_present() {
    let spec = ModelSpec {
        model: "m".into(),
        ..Default::default()
    };
    let bare = build_payload(&spec, &[], &[], true, None);
    assert_eq!(bare["model"], "m");
    assert_eq!(bare["temperature"], 0.2);
    assert_eq!(bare["stream"], true);
    assert!(bare.get("tools").is_none());
    assert!(bare.get("reasoning_effort").is_none());
    let with_tools = build_payload(
        &spec,
        &[],
        &[json!({"type":"function"})],
        false,
        Some("high"),
    );
    assert_eq!(with_tools["tool_choice"], "auto");
    assert_eq!(with_tools["reasoning_effort"], "high");
    assert_eq!(with_tools["stream"], false);
}

#[test]
fn split_tool_call_arguments_are_reassembled() {
    let mut acc = SseAccumulator::new("Qwen".into());
    for line in [
        r#"data: {"choices":[{"delta":{"reasoning_content":"thinking"}}]}"#,
        r#"data: {"choices":[{"delta":{"tool_calls":[{"index":0,"id":"abc","function":{"name":"navi","arguments":"{\"url\":"}}]}}]}"#,
        r#"data: {"choices":[{"delta":{"tool_calls":[{"index":0,"function":{"name":"gate","arguments":"\"https://example.com\"}"}}]}}]}"#,
        r#"data: {"choices":[],"usage":{"prompt_tokens":181,"completion_tokens":54,"prompt_tokens_details":{"cached_tokens":7}}}"#,
        "data: [DONE]",
    ] {
        acc.feed_line(line).unwrap();
    }
    let reply = acc.finish(true).unwrap();
    assert_eq!(
        reply.tool_calls,
        vec![ToolCall {
            id: "abc".into(),
            name: "navigate".into(),
            arguments: json!({"url":"https://example.com"})
        }]
    );
    assert_eq!(
        (reply.input_tokens, reply.output_tokens, reply.cached_tokens),
        (181, 54, 7)
    );
    assert_eq!(reply.reasoning, "thinking");
    assert_eq!(reply.model, "Qwen");
}

#[test]
fn content_deltas_are_emitted_and_joined() {
    let mut acc = SseAccumulator::new("m".into());
    let first = acc
        .feed_line(r#"data: {"choices":[{"delta":{"content":"Hel"}}]}"#)
        .unwrap();
    acc.feed_line("event: ping").unwrap();
    acc.feed_line(r#"data:{"choices":[{"delta":{"content":"lo"}}]}"#)
        .unwrap();
    assert_eq!(first, vec![Chunk::Content("Hel".into())]);
    assert_eq!(acc.finish(true).unwrap().content, "Hello");
}

#[test]
fn first_tool_name_emits_preparing_reasoning_chunk() {
    let mut acc = SseAccumulator::new("m".into());
    let chunks = acc
        .feed_line(r#"data: {"choices":[{"delta":{"tool_calls":[{"index":0,"function":{"name":"click"}}]}}]}"#)
        .unwrap();
    assert_eq!(
        chunks,
        vec![Chunk::Reasoning("Preparing tool click…\n".into())]
    );
}

#[test]
fn broken_arguments_are_flagged_with_default_id() {
    let mut acc = SseAccumulator::new("m".into());
    acc.feed_line(r#"data: {"choices":[{"delta":{"tool_calls":[{"index":2,"function":{"name":"done","arguments":"{oops"}}]}}]}"#)
        .unwrap();
    let reply = acc.finish(true).unwrap();
    assert_eq!(reply.tool_calls[0].id, "call_2");
    assert!(reply.tool_calls[0].arguments[INVALID_ARGUMENTS_KEY].is_string());
}

#[test]
fn stream_error_object_is_classified() {
    let mut acc = SseAccumulator::new("m".into());
    let err = acc
        .feed_line(r#"data: {"error":{"message":"Invalid API Key"}}"#)
        .unwrap_err();
    assert_eq!(err.kind, ErrorKind::PermanentModel);
}

#[test]
fn empty_stream_is_transient() {
    let err = SseAccumulator::new("m".into()).finish(true).unwrap_err();
    assert!(err.message.starts_with("empty stream"));
    assert_eq!(err.kind, ErrorKind::Transient);
    let failed = SseAccumulator::new("m".into()).finish(false).unwrap_err();
    assert!(failed.message.starts_with("stream failed"));
}

#[test]
fn non_stream_arguments_accept_string_or_object() {
    let msg = json!({"tool_calls":[
        {"id":"a","function":{"name":"click","arguments":"{\"ref\":\"e3\"}"}},
        {"function":{"name":"done","arguments":{"summary":"ok"}}},
        {"function":{"name":"  ","arguments":"{}"}}
    ]});
    let calls = parse_message_tool_calls(&msg);
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].arguments["ref"], "e3");
    assert_eq!(calls[1].id, "call_1");
    assert_eq!(calls[1].arguments["summary"], "ok");
}
