use agentic_core::checkpoint::{
    RunCheckpoint, RunStore, TrajectoryOptions, conversation_from_messages, export_run_record,
};
use serde_json::{Value, json};
use tempfile::tempdir;

const TASK: &str = "book a table for jane.doe@example.com";

fn messages() -> Vec<Value> {
    vec![
        json!({"role": "system", "content": "You are an agent"}),
        json!({"role": "user", "content": TASK}),
        json!({"role": "assistant", "content": null, "tool_calls": [{
            "id": "c1", "type": "function",
            "function": {"name": "type_text", "arguments": "{\"text\":\"call +62 812-3456-7890\"}"}
        }]}),
        json!({"role": "tool", "tool_call_id": "c1", "content": "opened /home/alice/notes via https://shop.test/a?token=abc123 ok"}),
        json!({"role": "user", "content": [
            {"type": "text", "text": "see page https://shop.test/p?id=77&session=zzz"},
            {"type": "image_url", "image_url": {"url": "data:image/png;base64,AAAA"}}
        ]}),
        json!({"role": "assistant", "content": "done"}),
        json!({"role": "assistant", "content": null}),
    ]
}

#[test]
fn roles_map_to_sharegpt_speakers() {
    let conversation = conversation_from_messages(&messages());
    let speakers: Vec<&str> = conversation
        .iter()
        .map(|turn| turn["from"].as_str().unwrap())
        .collect();
    assert_eq!(speakers, ["system", "human", "gpt", "tool", "human", "gpt"]);
}

#[test]
fn tool_calls_are_rendered_as_tagged_json() {
    let conversation = conversation_from_messages(&messages());
    let value = conversation[2]["value"].as_str().unwrap();
    assert!(value.starts_with("<tool_call>"));
    assert!(value.contains("\"name\":\"type_text\""));
}

#[test]
fn pii_is_redacted_everywhere() {
    let conversation = conversation_from_messages(&messages());
    let text = serde_json::to_string(&conversation).unwrap();
    for leaked in [
        "jane.doe",
        "812-3456",
        "alice",
        "abc123",
        "session=zzz",
        "AAAA",
    ] {
        assert!(!text.contains(leaked), "leaked {leaked}");
    }
    assert!(text.contains("<image>"));
    assert!(text.contains("<email>"));
}

#[test]
fn record_carries_metadata_and_scrubbed_task() {
    let dir = tempdir().unwrap();
    let store = RunStore::at(dir.path().join("runs"));
    let path = store.new_run_file();
    let checkpoint = RunCheckpoint {
        task: TASK.to_string(),
        step: 4,
        messages: messages(),
        pending: None,
        done: true,
        at: 77,
    };
    store.save(&path, &checkpoint).unwrap();
    let record = export_run_record(&path, None, dir.path(), &TrajectoryOptions::default()).unwrap();
    assert_eq!(record["step"], 4);
    assert_eq!(record["done"], true);
    assert_eq!(record["at"], 77);
    assert_eq!(record["task"], "book a table for <email>");
    assert!(record.get("images").is_none());
}
