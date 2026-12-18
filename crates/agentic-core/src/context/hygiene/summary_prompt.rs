use serde_json::{Value, json};

const SUMMARY_INSTRUCTIONS: &str = "Ringkas riwayat kerja agen berikut menjadi catatan progres yang padat, dalam bahasa yang sama dengan tugasnya. Pertahankan tujuan, langkah yang berhasil, data penting (angka, URL, nama, isian form), kegagalan beserta penyebabnya, dan setiap ID [obs#N] yang masih relevan. Jangan menambah fakta baru. Tulis paling banyak 20 poin, tanpa pembuka.";
const LINE_CAP_CHARS: usize = 600;
const TRANSCRIPT_CAP_CHARS: usize = 16_000;

pub fn summary_request(middle: &[Value]) -> Vec<Value> {
    vec![
        json!({ "role": "system", "content": SUMMARY_INSTRUCTIONS }),
        json!({ "role": "user", "content": transcript(middle) }),
    ]
}

fn transcript(middle: &[Value]) -> String {
    let mut text = String::new();
    for line in middle.iter().filter_map(transcript_line) {
        if text.len() + line.len() > TRANSCRIPT_CAP_CHARS {
            break;
        }
        text.push_str(&line);
        text.push('\n');
    }
    text
}

fn transcript_line(message: &Value) -> Option<String> {
    let role = message["role"].as_str().unwrap_or_default();
    let body = message["content"].as_str().unwrap_or_default();
    let calls: Vec<String> = message["tool_calls"]
        .as_array()
        .map(|calls| calls.iter().map(call_line).collect())
        .unwrap_or_default();
    let text = format!("{body} {}", calls.join(", "));
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let capped: String = text.chars().take(LINE_CAP_CHARS).collect();
    Some(format!("{role}: {capped}"))
}

fn call_line(call: &Value) -> String {
    let function = &call["function"];
    let name = function["name"].as_str().unwrap_or_default();
    let arguments = function["arguments"].as_str().unwrap_or_default();
    format!("{name}({arguments})")
}
