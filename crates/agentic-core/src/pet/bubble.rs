use serde::Serialize;

const USER_ECHO_PREFIX: &str = "You:";
const NOISY_PREFIXES: [&str; 3] = ["🤖", "↻", USER_ECHO_PREFIX];
const RUST_HELPER_PHRASE: &str = "Running a local Rust helper";
const NO_MODELS_PHRASE: &str = "No AI models configured";
const MAX_BUBBLE_CHARS: usize = 220;
const TRUNCATION_MARK: char = '…';

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Expression {
    Jump,
    Surprised,
    Nervous,
    Wink,
    Smile,
    Tired,
    Coding,
    Sad,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Bubble {
    pub text: String,
    pub expression: Expression,
}

const PREFIX_EXPRESSIONS: [(&str, Expression); 9] = [
    ("✓", Expression::Jump),
    ("❓", Expression::Surprised),
    ("✕", Expression::Nervous),
    ("▶", Expression::Wink),
    ("🔌", Expression::Wink),
    ("💬", Expression::Smile),
    ("⏸", Expression::Tired),
    ("⏳", Expression::Tired),
    ("⚠", Expression::Nervous),
];

const PHRASE_EXPRESSIONS: [(&str, Expression); 2] = [
    (RUST_HELPER_PHRASE, Expression::Coding),
    (NO_MODELS_PHRASE, Expression::Sad),
];

pub fn format_agent_bubble(line: &str) -> Option<Bubble> {
    let line = line.trim();
    if line.is_empty() || is_noisy(line) {
        return None;
    }
    let (text, expression) = classify(line);
    if text.is_empty() {
        return None;
    }
    Some(Bubble {
        text: truncate(text),
        expression,
    })
}

fn is_noisy(line: &str) -> bool {
    NOISY_PREFIXES.iter().any(|prefix| line.starts_with(prefix))
}

fn classify(line: &str) -> (&str, Expression) {
    for (prefix, expression) in PREFIX_EXPRESSIONS {
        if let Some(rest) = line.strip_prefix(prefix) {
            return (rest.trim(), expression);
        }
    }
    for (phrase, expression) in PHRASE_EXPRESSIONS {
        if line.starts_with(phrase) {
            return (line, expression);
        }
    }
    (line, Expression::Smile)
}

fn truncate(text: &str) -> String {
    if text.chars().count() <= MAX_BUBBLE_CHARS {
        return text.to_string();
    }
    let mut cut: String = text.chars().take(MAX_BUBBLE_CHARS).collect();
    cut.push(TRUNCATION_MARK);
    cut
}
