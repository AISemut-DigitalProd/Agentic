#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureKind {
    SelectorNotFound,
    NetworkTransient,
    Timeout,
    AuthRequired,
    Blocked,
    ToolError,
}

const AUTH_NEEDLES: [&str; 6] = ["401", "403", "login", "sign-in", "sign in", "oauth"];
const BLOCKED_NEEDLES: [&str; 6] = [
    "captcha",
    "blocked",
    "denied",
    "forbidden",
    "robot check",
    "access denied",
];
const NETWORK_NEEDLES: [&str; 9] = [
    "429",
    "502",
    "503",
    "504",
    "connection reset",
    "connection refused",
    "dns",
    "enotfound",
    "network error",
];
const TIMEOUT_NEEDLES: [&str; 4] = ["timeout", "timed out", "etimedout", "deadline exceeded"];
const SELECTOR_NEEDLES: [&str; 5] = [
    "selector",
    "not found",
    "no element",
    "element not found",
    "no such element",
];

impl FailureKind {
    pub fn is_retryable(self) -> bool {
        !matches!(self, Self::AuthRequired | Self::Blocked)
    }

    pub fn recovery_hint(self) -> &'static str {
        match self {
            Self::SelectorNotFound => {
                "The element was not found. Re-observe the page (inspect_page/inspect_visual), then use a fresh ref or wait_selector before retrying."
            }
            Self::NetworkTransient => {
                "Temporary network/HTTP error. Wait a moment, then retry; if it repeats, switch URL, model, or route."
            }
            Self::Timeout => {
                "The action timed out. Retry with a smaller scope or a longer wait, or skip it after re-observing the page."
            }
            Self::AuthRequired => {
                "Sign-in required. Ask the user to sign in, then resume; never ask for or type passwords."
            }
            Self::Blocked => {
                "The site blocked automation. Ask the user to complete the check or choose another route."
            }
            Self::ToolError => {
                "Re-read the tool schema and arguments, correct the call, then retry once."
            }
        }
    }

    fn label_and_guidance(self) -> (&'static str, &'static str) {
        match self {
            Self::SelectorNotFound => (
                "element not found",
                "Re-observe the page and retry with a fresh selector or click_xy.",
            ),
            Self::NetworkTransient => (
                "temporary network failure",
                "Wait briefly, then retry or switch URL/model.",
            ),
            Self::Timeout => ("timed out", "Retry with a smaller scope or a longer wait."),
            Self::AuthRequired => (
                "sign-in required",
                "Ask the user to sign in, then resume. Never ask for or type passwords.",
            ),
            Self::Blocked => (
                "blocked by the site",
                "Pause and ask the user to complete the check or choose another route.",
            ),
            Self::ToolError => (
                "tool failed",
                "Correct the action arguments, then retry once.",
            ),
        }
    }
}

pub fn classify_failure(detail: &str) -> FailureKind {
    let detail = detail.to_ascii_lowercase();
    let has = |needles: &[&str]| needles.iter().any(|needle| detail.contains(needle));
    if has(&AUTH_NEEDLES) {
        FailureKind::AuthRequired
    } else if has(&BLOCKED_NEEDLES) {
        FailureKind::Blocked
    } else if has(&NETWORK_NEEDLES) {
        FailureKind::NetworkTransient
    } else if has(&TIMEOUT_NEEDLES) {
        FailureKind::Timeout
    } else if has(&SELECTOR_NEEDLES) {
        FailureKind::SelectorNotFound
    } else {
        FailureKind::ToolError
    }
}

const SUMMARY_ACTION_CHARS: usize = 80;
const SUMMARY_DETAIL_CHARS: usize = 140;
const ELLIPSIS: char = '…';

pub fn summarize_failure_human(kind: FailureKind, action: &str, detail: &str) -> String {
    let action = truncate_clean(action, SUMMARY_ACTION_CHARS);
    let detail = truncate_clean(detail, SUMMARY_DETAIL_CHARS);
    let (label, guidance) = kind.label_and_guidance();
    format!("{action}: {label} — {detail}. {guidance}")
}

fn truncate_clean(text: &str, max: usize) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out: String = collapsed.chars().take(max).collect();
    if collapsed.chars().count() > max {
        out.push(ELLIPSIS);
    }
    out
}
