use agentic_core::threads::{PRIOR_MESSAGE_LIMIT, prior_messages};
use serde_json::{Value, json};

fn user(text: &str) -> Value {
    json!({"role": "user", "content": text})
}

fn assistant(text: &str) -> Value {
    json!({"role": "assistant", "content": text})
}

fn done_call(summary: &str) -> Value {
    json!({
        "role": "assistant",
        "content": null,
        "tool_calls": [{
            "id": "call_0",
            "type": "function",
            "function": {"name": "done", "arguments": json!({"summary": summary}).to_string()}
        }]
    })
}

#[test]
fn done_summary_is_extracted_from_tool_calls_and_json_replies() {
    let history = vec![
        user("cari berita banjir bandung"),
        done_call("ringkasan berita"),
        user("lanjut"),
        assistant(r#"{"action":"done","summary":"ringkasan kedua"}"#),
    ];
    let prior = prior_messages(&history, "buka sumbernya");
    let texts: Vec<&str> = prior.iter().filter_map(|m| m["content"].as_str()).collect();
    assert_eq!(
        texts,
        [
            "cari berita banjir bandung",
            "ringkasan berita",
            "lanjut",
            "ringkasan kedua"
        ]
    );
}

#[test]
fn internal_turns_and_action_only_json_are_dropped() {
    let history = vec![
        user("cari berita banjir bandung"),
        assistant(r#"{"action":"click","selector":"a"}"#),
        user("OBSERVATION: ok"),
        user("SELF-REVIEW GATE: check"),
        user("CHECKPOINT WARNING: slow"),
        assistant("selesai"),
    ];
    let prior = prior_messages(&history, "buka sumbernya");
    assert_eq!(prior.len(), 2);
}

#[test]
fn assistant_turns_are_clipped_on_char_boundaries() {
    let history = vec![user("tulis cerita"), assistant(&"é".repeat(2000))];
    let prior = prior_messages(&history, "lanjut");
    assert_eq!(prior[1]["content"].as_str().unwrap().chars().count(), 1200);
}

#[test]
fn history_is_limited() {
    let mut history = Vec::new();
    for index in 0..PRIOR_MESSAGE_LIMIT {
        history.push(user(&format!("pertanyaan {index}")));
        history.push(assistant(&format!("jawaban {index}")));
    }
    assert!(prior_messages(&history, "lanjut").len() <= PRIOR_MESSAGE_LIMIT);
}

#[test]
fn unrelated_long_prompt_keeps_only_the_latest_exchange() {
    let history = vec![
        user("coba liat chart saham Telkom"),
        assistant("chart sudah dibuka"),
        user("cari berita banjir bandung"),
        assistant("ini beritanya"),
    ];
    let prior = prior_messages(
        &history,
        "tolong carikan resep nasi goreng untuk makan malam keluarga",
    );
    assert_eq!(prior.len(), 2);
    assert_eq!(prior[0]["content"], "cari berita banjir bandung");
}

#[test]
fn short_prompt_keeps_full_history() {
    let history = vec![
        user("coba liat chart saham Telkom"),
        assistant("chart sudah dibuka"),
        user("cari berita banjir bandung"),
        assistant("ini beritanya"),
    ];
    assert_eq!(prior_messages(&history, "resep nasi goreng").len(), 4);
}

#[test]
fn handoff_turn_is_dropped_and_short_reply_keeps_trailing_question() {
    let long_prefix = "Built files successfully. ".repeat(80);
    let question = "Mau saya lanjutkan npm install && npm run dev sekarang?";
    let full_done = format!("{long_prefix}{question}");
    let history = vec![
        user("=== AUTO-CONTINUATION HANDOFF (Job #2) ===\nOriginal goal: build pacman"),
        done_call(&full_done),
    ];
    let prior = prior_messages(&history, "ya");
    assert_eq!(prior.len(), 1);
    assert_eq!(prior[0]["role"], "assistant");
    let content = prior[0]["content"].as_str().unwrap();
    assert!(content.ends_with(question), "trailing question missing: {content}");
}
