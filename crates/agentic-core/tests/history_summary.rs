use agentic_core::context::hygiene::{
    IDENTICAL_RESULT_MIN_CHARS, SUMMARY_HEADER, dedupe_identical_results, deterministic_summary,
    summary_request,
};
use serde_json::{Value, json};

#[test]
fn earlier_summary_is_carried_in_full() {
    let earlier = "- poin lama yang panjang sekali";
    let middle = vec![json!({ "role": "user", "content": format!("{SUMMARY_HEADER}\n{earlier}") })];
    assert_eq!(deterministic_summary(&middle), earlier);
}

#[test]
fn summary_request_keeps_observation_ids() {
    let middle = vec![json!({ "role": "tool", "content": "[obs#7] Judul … recall" })];
    let request = summary_request(&middle);
    assert_eq!(request[0]["role"], "system");
    assert!(request[1]["content"].as_str().unwrap().contains("[obs#7]"));
}

const SECTIONS: [&str; 8] = [
    "## Objective",
    "## Requirements",
    "## Decisions",
    "## Done",
    "## Active Work",
    "## Blocked",
    "## Next Move",
    "## Files and URLs",
];

#[test]
fn summary_request_lists_every_mandatory_section_in_order() {
    let middle = vec![json!({ "role": "user", "content": "halo" })];
    let instructions = summary_request(&middle)[0]["content"]
        .as_str()
        .unwrap()
        .to_string();
    let positions: Vec<usize> = SECTIONS
        .iter()
        .map(|section| instructions.find(section).expect(section))
        .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(instructions.contains("mandatory"));
}

#[test]
fn previous_summary_is_fed_back_as_an_update() {
    let middle = vec![
        json!({ "role": "user", "content": format!("{SUMMARY_HEADER}\n## Objective\ncari harga") }),
        json!({ "role": "assistant", "content": "langkah baru" }),
    ];
    let request = summary_request(&middle);
    let system = request[0]["content"].as_str().unwrap();
    let user = request[1]["content"].as_str().unwrap();
    assert!(system.starts_with("Update the previous summary"));
    assert!(user.starts_with("previous summary:\n## Objective\ncari harga"));
    assert!(user.contains("new messages:\nassistant: langkah baru"));
    assert!(!user.contains(SUMMARY_HEADER));
}

#[test]
fn fresh_history_is_summarized_from_scratch() {
    let middle = vec![json!({ "role": "assistant", "content": "langkah" })];
    let request = summary_request(&middle);
    assert!(
        request[0]["content"]
            .as_str()
            .unwrap()
            .starts_with("Summarize")
    );
    assert!(
        !request[1]["content"]
            .as_str()
            .unwrap()
            .contains("previous summary:")
    );
}

fn long_result(call_id: &str, body: &str) -> Value {
    json!({ "role": "tool", "tool_call_id": call_id, "content": body.repeat(IDENTICAL_RESULT_MIN_CHARS) })
}

#[test]
fn repeated_long_results_become_a_stub() {
    let mut messages = vec![
        long_result("a", "x"),
        long_result("b", "x"),
        long_result("c", "x"),
    ];
    assert_eq!(dedupe_identical_results(&mut messages), 2);
    assert_eq!(
        messages[0]["content"].as_str().unwrap().len(),
        IDENTICAL_RESULT_MIN_CHARS
    );
    for message in &messages[1..] {
        let text = message["content"].as_str().unwrap();
        assert!(text.contains("tool call a"));
        assert!(text.len() < IDENTICAL_RESULT_MIN_CHARS);
    }
}

#[test]
fn distinct_or_short_results_are_untouched() {
    let short = json!({ "role": "tool", "content": "ok" });
    let mut messages = vec![
        long_result("a", "x"),
        long_result("b", "y"),
        short.clone(),
        short,
    ];
    assert_eq!(dedupe_identical_results(&mut messages), 0);
    assert_eq!(
        messages[1]["content"].as_str().unwrap().len(),
        IDENTICAL_RESULT_MIN_CHARS
    );
}
