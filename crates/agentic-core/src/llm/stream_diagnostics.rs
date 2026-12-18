use std::time::Duration;

const RAW_CAPTURE_CHARS: usize = 600;
const TRANSPORT_PREVIEW_CHARS: usize = 300;
const RAW_PREVIEW_CHARS: usize = 400;
const UNKNOWN_FINISH: &str = "unknown";
const ELLIPSIS: char = '…';
const LINE_BREAK: char = '\n';

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StreamDiagnostics {
    pub finish_reason: String,
    pub reasoning_chars: usize,
    pub content_chars: usize,
    pub elapsed: Duration,
    pub transport_error: String,
    pub raw: String,
}

impl StreamDiagnostics {
    pub fn push_raw(&mut self, line: &str) {
        let line = line.trim();
        if line.is_empty() || self.raw.chars().count() >= RAW_CAPTURE_CHARS {
            return;
        }
        self.raw.push_str(line);
        self.raw.push(LINE_BREAK);
    }

    pub fn describe(&self, reason: &str) -> String {
        let finish = match self.finish_reason.as_str() {
            "" => UNKNOWN_FINISH,
            finish => finish,
        };
        let mut out = format!(
            "{reason} [finish_reason={finish}, reasoning_chars={}, content_chars={}, elapsed_ms={}]",
            self.reasoning_chars,
            self.content_chars,
            self.elapsed.as_millis()
        );
        append_field(
            &mut out,
            "transport",
            &self.transport_error,
            TRANSPORT_PREVIEW_CHARS,
        );
        append_field(&mut out, "raw", &self.raw, RAW_PREVIEW_CHARS);
        out
    }
}

fn append_field(out: &mut String, name: &str, value: &str, max_chars: usize) {
    let value = value.trim();
    if value.is_empty() {
        return;
    }
    out.push_str(&format!(" {name}={:?}", short_text(value, max_chars)));
}

pub fn short_text(text: &str, max_chars: usize) -> String {
    let clean: String = text
        .chars()
        .filter(|c| !c.is_control() || *c == LINE_BREAK)
        .collect();
    if clean.chars().count() <= max_chars {
        return clean;
    }
    let mut head: String = clean.chars().take(max_chars).collect();
    head.push(ELLIPSIS);
    head
}
