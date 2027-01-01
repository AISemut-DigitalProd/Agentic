use std::sync::OnceLock;

use regex::Regex;

use super::verify::VerifyNag;
use crate::agent::AgentState;
use crate::ui_text::PROMISE_GATE_LOG;

pub const PROMISE_NAG: &str = "FOLLOW-THROUGH GATE: your final answer ends by announcing work you have not done yet. Do that work now with the right tool in this turn, then call done with the real result. If you cannot do it, say plainly what is missing instead of promising it.";
pub const PROMISE_REPEAT_NAG: &str = "FOLLOW-THROUGH GATE, SECOND TIME: you again only announced the work. Do not write any text now. Your next message must be a tool call that does the work (for example `execute_python` on the fetched data, then `render_openui` for the chart). Only after the tools succeed, write the full final answer with the real result.";
const PROMISE_MAX_CHARS: usize = 400;
const PROMISE_TAIL_CHARS: usize = 160;
const QUESTION_MARK: char = '?';
const TRAILING_PROMISE_PATTERN: &str = r"(?i)(?:\blet me now\b|\bi(?:'|\x{2019})?ll now\b|\bi will now\b|\bnow i(?:(?:'|\x{2019})ll| will)\b|\bnext[,:] i\b|\b(?:sekarang|selanjutnya|berikutnya|kemudian) (?:saya|aku) akan\b|\b(?:saya|aku) akan (?:sekarang|segera|lanjut)\b|\b(?:biar|mari) (?:saya|aku)\b)[^.!?\n]{0,100}[.:\x{2026}]?\s*$";
const LONE_ANNOUNCEMENT_PATTERN: &str = r"(?i)^(?:i(?:'|\x{2019})?ll|i will|let me|i am going to|(?:saya|aku) (?:akan|mau)|(?:biar|mari) (?:saya|aku|kita))\b[^.!?\n]*[.:\x{2026}]?$";

fn trailing_promise_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(TRAILING_PROMISE_PATTERN).expect("promise pattern is valid"))
}

fn lone_announcement_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(LONE_ANNOUNCEMENT_PATTERN).expect("announcement pattern is valid")
    })
}

fn tail(text: &str) -> &str {
    let skip = text.chars().count().saturating_sub(PROMISE_TAIL_CHARS);
    let start = text.char_indices().nth(skip).map_or(0, |(index, _)| index);
    &text[start..]
}

pub fn ends_with_promise(summary: &str) -> bool {
    let text = summary.trim();
    if text.is_empty() || text.chars().count() > PROMISE_MAX_CHARS || text.ends_with(QUESTION_MARK)
    {
        return false;
    }
    lone_announcement_regex().is_match(text) || trailing_promise_regex().is_match(tail(text))
}

fn next_promise_nag(state: &mut AgentState) -> Option<&'static str> {
    if !state.gates.promise {
        state.gates.promise = true;
        return Some(PROMISE_NAG);
    }
    if !state.gates.promise_repeat {
        state.gates.promise_repeat = true;
        return Some(PROMISE_REPEAT_NAG);
    }
    None
}

pub fn promise_gate(state: &mut AgentState, summary: &str) -> Option<VerifyNag> {
    if !ends_with_promise(summary) {
        return None;
    }
    next_promise_nag(state).map(|message| VerifyNag {
        message: message.to_string(),
        log: PROMISE_GATE_LOG,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_trailing_promise_is_caught() {
        assert!(ends_with_promise(
            "I found the file. I'll now open it and fix the bug."
        ));
        assert!(ends_with_promise("Got it. Let me now check the page…"));
    }

    #[test]
    fn indonesian_trailing_promise_is_caught() {
        assert!(ends_with_promise(
            "Halamannya sudah terbuka. Sekarang saya akan mengisi formnya."
        ));
        assert!(ends_with_promise("Oke, biar saya cek dulu harganya:"));
    }

    #[test]
    fn lone_announcement_sentence_is_caught() {
        assert!(ends_with_promise(
            "Saya akan mengambil data harga Bitcoin 30 hari terakhir dari CoinGecko, lalu membuat chart tren dan menjelaskan polanya."
        ));
        assert!(ends_with_promise(
            "I'll fetch the prices and draw the chart."
        ));
        assert!(!ends_with_promise(
            "Saya akan jelaskan singkat. Harga naik 4% dalam 30 hari."
        ));
    }

    #[test]
    fn finished_answer_is_not_a_promise() {
        assert!(!ends_with_promise(
            "Harga saat ini Rp15.000. Saya akan sekarang berhenti di sini? Tidak."
        ));
        assert!(!ends_with_promise("File sudah diperbaiki dan tes lulus."));
        assert!(!ends_with_promise(
            "I'll now explain: the answer is 42. That is all."
        ));
    }

    #[test]
    fn question_to_the_user_is_not_a_promise() {
        assert!(!ends_with_promise(
            "Mau saya lanjut? Biar saya tahu dulu formatnya?"
        ));
    }

    #[test]
    fn repeated_announcement_gets_a_stronger_second_nag_then_stops() {
        let mut state = AgentState::default();
        let answer = "Saya akan memproses data dan membuat chart serta menjelaskan trennya.";
        let first = promise_gate(&mut state, answer).expect("first nag");
        assert_eq!(first.message, PROMISE_NAG);
        let second = promise_gate(&mut state, answer).expect("second nag");
        assert_eq!(second.message, PROMISE_REPEAT_NAG);
        assert!(promise_gate(&mut state, answer).is_none());
    }

    #[test]
    fn long_reply_is_not_a_promise() {
        let long = format!("{} Sekarang saya akan lanjut.", "isi ".repeat(120));
        assert!(!ends_with_promise(&long));
    }
}
