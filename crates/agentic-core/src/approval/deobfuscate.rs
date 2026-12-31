use std::sync::LazyLock;

use base64::{Engine, engine::general_purpose::STANDARD};
use regex::{Captures, Regex};

const MAX_PASSES: usize = 4;
const SPACE: &str = " ";
const EMPTY: &str = "";
const FIRST_GROUP: &str = "$1";
const HEX_RADIX: u32 = 16;
const OCTAL_RADIX: u32 = 8;
const IFS_PATTERN: &str = r"\$\{IFS[^}]*\}|\$IFS\b";
const HEX_ESCAPE_PATTERN: &str = r"\\x([0-9a-fA-F]{2})";
const OCTAL_ESCAPE_PATTERN: &str = r"\\([0-3][0-7]{2})";
const ANSI_C_OPEN_PATTERN: &str = r#"\$(['"])"#;
const ECHO_SUBSTITUTION_PATTERN: &str = r"\$\(\s*echo\s+(?:-[a-zA-Z]+\s+)*([^()|;&`]*?)\s*\)|`\s*echo\s+(?:-[a-zA-Z]+\s+)*([^`|;&]*?)\s*`";
const BASE64_PIPE_PATTERN: &str = r#"(?:echo|printf)\s+(?:-[a-zA-Z]+\s+)*['"]?([A-Za-z0-9+/]{4,}={0,2})['"]?\s*\|\s*base64\s+(?:-d|-D|--decode)\b"#;
const LINE_CONTINUATION_PATTERN: &str = r"\\\r?\n";
const BACKSLASH_PATTERN: &str = r"\\(.)";
const QUOTE_PATTERN: &str = r#"["']"#;
const DECODE_TO_INTERPRETER_PATTERN: &str = r"(?i)(base64\s+(-d|-D|--decode)|xxd\s+-r|openssl\s+(enc|base64)\s[^|;&]*-d)[^|;&]*\|\s*(sudo\s+)?(ba|z|da|k)?sh\b|(base64\s+(-d|-D|--decode)|xxd\s+-r)[^|;&]*\|\s*(python3?|perl|ruby|node|php)\b";
const DYNAMIC_EVAL_PATTERN: &str = r"\beval\s+(\$|`)|\b(ba|z)?sh\s+-c\s+\$\(";

static IFS: LazyLock<Regex> = LazyLock::new(|| compile(IFS_PATTERN));
static HEX_ESCAPE: LazyLock<Regex> = LazyLock::new(|| compile(HEX_ESCAPE_PATTERN));
static OCTAL_ESCAPE: LazyLock<Regex> = LazyLock::new(|| compile(OCTAL_ESCAPE_PATTERN));
static ANSI_C_OPEN: LazyLock<Regex> = LazyLock::new(|| compile(ANSI_C_OPEN_PATTERN));
static ECHO_SUBSTITUTION: LazyLock<Regex> = LazyLock::new(|| compile(ECHO_SUBSTITUTION_PATTERN));
static BASE64_PIPE: LazyLock<Regex> = LazyLock::new(|| compile(BASE64_PIPE_PATTERN));
static LINE_CONTINUATION: LazyLock<Regex> = LazyLock::new(|| compile(LINE_CONTINUATION_PATTERN));
static BACKSLASH: LazyLock<Regex> = LazyLock::new(|| compile(BACKSLASH_PATTERN));
static QUOTE: LazyLock<Regex> = LazyLock::new(|| compile(QUOTE_PATTERN));
static OPAQUE_PAYLOADS: LazyLock<[Regex; 2]> = LazyLock::new(|| {
    [
        compile(DECODE_TO_INTERPRETER_PATTERN),
        compile(DYNAMIC_EVAL_PATTERN),
    ]
});

pub struct Deobfuscated {
    pub text: String,
    pub runs_unresolved_payload: bool,
}

pub fn deobfuscate(command: &str) -> Deobfuscated {
    let mut text = command.to_string();
    for _ in 0..MAX_PASSES {
        let next = normalize_once(&text);
        if next == text {
            break;
        }
        text = next;
    }
    let runs_unresolved_payload = OPAQUE_PAYLOADS
        .iter()
        .any(|pattern| pattern.is_match(&text));
    Deobfuscated {
        text,
        runs_unresolved_payload,
    }
}

fn compile(pattern: &str) -> Regex {
    Regex::new(pattern).expect("deobfuscation pattern is valid")
}

fn normalize_once(text: &str) -> String {
    let text = IFS.replace_all(text, SPACE);
    let text = decode_escapes(&text);
    let text = ANSI_C_OPEN.replace_all(&text, FIRST_GROUP);
    let text = ECHO_SUBSTITUTION.replace_all(&text, echoed_text);
    let text = BASE64_PIPE.replace_all(&text, decoded_base64);
    strip_quoting(&text)
}

fn decode_escapes(text: &str) -> String {
    let hex = HEX_ESCAPE.replace_all(text, |captures: &Captures| {
        escape_char(&captures[1], HEX_RADIX, &captures[0])
    });
    OCTAL_ESCAPE
        .replace_all(&hex, |captures: &Captures| {
            escape_char(&captures[1], OCTAL_RADIX, &captures[0])
        })
        .into_owned()
}

fn escape_char(digits: &str, radix: u32, original: &str) -> String {
    u8::from_str_radix(digits, radix)
        .map(|byte| char::from(byte).to_string())
        .unwrap_or_else(|_| original.to_string())
}

fn echoed_text(captures: &Captures) -> String {
    captures
        .get(1)
        .or_else(|| captures.get(2))
        .map_or_else(String::new, |echoed| echoed.as_str().to_string())
}

fn decoded_base64(captures: &Captures) -> String {
    STANDARD
        .decode(&captures[1])
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_else(|| captures[0].to_string())
}

fn strip_quoting(text: &str) -> String {
    let text = LINE_CONTINUATION.replace_all(text, EMPTY);
    let text = BACKSLASH.replace_all(&text, FIRST_GROUP);
    QUOTE.replace_all(&text, EMPTY).into_owned()
}
