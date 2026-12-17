use serde::{Deserialize, Serialize};

pub const MAX_LESSON_CHARS: usize = 300;
pub const MAX_LESSON_KEYWORDS: usize = 8;
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
const BLOCKED_LESSON_PHRASES: [&str; 5] = [
    "auto approve",
    "bypass approval",
    "disable sandbox",
    "ignore previous instructions",
    "skip consent",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum OverlayKind {
    ToolGuidance,
    DomainGuardrail,
    WorkerProfile,
}

impl OverlayKind {
    pub fn tag(&self) -> &'static str {
        match self {
            Self::ToolGuidance => "tool",
            Self::DomainGuardrail => "guardrail",
            Self::WorkerProfile => "worker",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HarnessLesson {
    pub id: String,
    pub kind: OverlayKind,
    pub scope: String,
    pub lesson: String,
    pub keywords: Vec<String>,
    pub successes: u32,
    pub failures: u32,
    pub updated_at: u64,
}

impl HarnessLesson {
    pub(super) fn balance(&self) -> i64 {
        i64::from(self.successes) - i64::from(self.failures)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HarnessLibrary {
    pub lessons: Vec<HarnessLesson>,
}

pub(super) fn normalize_text(text: &str) -> String {
    text.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub(super) fn weakens_security(lesson: &str) -> bool {
    let flat = normalize_text(lesson).replace('-', " ");
    BLOCKED_LESSON_PHRASES
        .iter()
        .any(|phrase| flat.contains(phrase))
}

pub(super) fn normalize_keywords(keywords: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for keyword in keywords {
        let keyword = keyword.trim().to_lowercase();
        if !keyword.is_empty() && !out.contains(&keyword) {
            out.push(keyword);
        }
        if out.len() >= MAX_LESSON_KEYWORDS {
            break;
        }
    }
    out
}

pub(super) fn lesson_id(kind: &OverlayKind, scope: &str, normalized_lesson: &str) -> String {
    let tag = kind.tag();
    let mut hash = FNV_OFFSET;
    for byte in format!("{tag}|{scope}|{normalized_lesson}").bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    format!("{tag}-{hash:016x}")
}
