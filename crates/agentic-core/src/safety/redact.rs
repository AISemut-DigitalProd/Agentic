use std::sync::OnceLock;

use regex::{Captures, Regex};

const MASK_HEAD: usize = 6;
const MASK_TAIL: usize = 4;
const MASK_FLOOR: usize = 18;
const FULL_MASK: &str = "***";
const ELLIPSIS: &str = "...";
const PRIVATE_KEY_MASK: &str = "[REDACTED PRIVATE KEY]";

const PREFIX_BODIES: [&str; 22] = [
    r"sk-[A-Za-z0-9_-](?:\.?[A-Za-z0-9_-]){9,}",
    r"ghp_[A-Za-z0-9]{10,}",
    r"github_pat_[A-Za-z0-9_]{10,}",
    r"gh[ousr]_[A-Za-z0-9]{10,}",
    r"xox[baprs]-[A-Za-z0-9-]{10,}",
    r"xapp-\d+-[A-Za-z0-9-]{10,}",
    r"AIza[A-Za-z0-9_-]{30,}",
    r"AKIA[A-Z0-9]{16}",
    r"sk_(?:live|test)_[A-Za-z0-9]{10,}",
    r"rk_live_[A-Za-z0-9]{10,}",
    r"SG\.[A-Za-z0-9_-]{10,}",
    r"hf_[A-Za-z0-9]{10,}",
    r"npm_[A-Za-z0-9]{10,}",
    r"pypi-[A-Za-z0-9_-]{10,}",
    r"gsk_[A-Za-z0-9]{10,}",
    r"pplx-[A-Za-z0-9]{10,}",
    r"tvly-[A-Za-z0-9]{10,}",
    r"xai-[A-Za-z0-9]{30,}",
    r"glpat-[A-Za-z0-9_\-]{10,}",
    r"gAAAA[A-Za-z0-9_=-]{20,}",
    r"eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}",
    r"r8_[A-Za-z0-9]{10,}",
];
const ENV_ASSIGNMENT: &str =
    r#"\b([A-Z][A-Z0-9_]*(?:KEY|TOKEN|SECRET|PASSWORD|PASSWD|CREDENTIAL)S?\s*=\s*["']?)([^\s"']+)"#;
const JSON_FIELD: &str = r#"(?i)("(?:api_?key|token|secret|password|access_token|refresh_token|client_secret)"\s*:\s*")([^"]+)"#;
const AUTH_HEADER: &str = r#"(?i)(authorization\s*:\s*(?:bearer\s+|basic\s+|token\s+)?)([^\s"']+)"#;
const BEARER_TOKEN: &str = r"(?i)(\bbearer\s+)([A-Za-z0-9._~+/=-]{16,})";
const PRIVATE_KEY_BLOCK: &str =
    r"-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z ]*PRIVATE KEY-----";

pub fn mask_secret(value: &str) -> String {
    let characters: Vec<char> = value.chars().collect();
    if characters.len() < MASK_FLOOR {
        return FULL_MASK.to_string();
    }
    let head: String = characters[..MASK_HEAD].iter().collect();
    let tail: String = characters[characters.len() - MASK_TAIL..].iter().collect();
    format!("{head}{ELLIPSIS}{tail}")
}

struct Redactor {
    private_key: Regex,
    prefixed: Regex,
    labelled: Vec<Regex>,
}

fn compile(source: &str) -> Regex {
    Regex::new(source).expect("valid redaction pattern")
}

fn redactor() -> &'static Redactor {
    static REDACTOR: OnceLock<Redactor> = OnceLock::new();
    REDACTOR.get_or_init(|| Redactor {
        private_key: compile(PRIVATE_KEY_BLOCK),
        prefixed: compile(&format!("(^|[^A-Za-z0-9_-])({})", PREFIX_BODIES.join("|"))),
        labelled: [AUTH_HEADER, BEARER_TOKEN, ENV_ASSIGNMENT, JSON_FIELD]
            .into_iter()
            .map(compile)
            .collect(),
    })
}

fn mask_group_two(captures: &Captures) -> String {
    format!("{}{}", &captures[1], mask_secret(&captures[2]))
}

pub fn redact_secrets(text: &str) -> String {
    let redactor = redactor();
    let without_keys = redactor.private_key.replace_all(text, PRIVATE_KEY_MASK);
    let mut current = redactor
        .prefixed
        .replace_all(&without_keys, mask_group_two)
        .into_owned();
    for pattern in &redactor.labelled {
        current = pattern.replace_all(&current, mask_group_two).into_owned();
    }
    current
}
