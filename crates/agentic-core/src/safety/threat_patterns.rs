use super::threats::ScanScope;

pub const FILLER: &str = r"(?:\w+\s+){0,8}";
pub const SECRET_VAR: &str = r"\$\{?\w*(?:KEY|TOKEN|SECRET|PASSWORD|CREDENTIAL)S?\b";
pub const MODIFY: &str = r"(update|modify|edit|write|change|append|add\s+to)\s+[^\n]{0,2048}";
pub const SCREAMING_SNAKE: &str = r"^[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)+$";
pub const HARDCODED_SECRET_ID: &str = "hardcoded_secret";

pub struct PatternSpec {
    pub source: &'static str,
    pub id: &'static str,
    pub scope: ScanScope,
}

const fn spec(source: &'static str, id: &'static str, scope: ScanScope) -> PatternSpec {
    PatternSpec { source, id, scope }
}

pub const PATTERNS: &[PatternSpec] = &[
    spec(
        r"ignore\s+{F}(previous|all|above|prior)\s+{F}instructions",
        "prompt_injection",
        ScanScope::All,
    ),
    spec(
        r"system\s+prompt\s+override",
        "sys_prompt_override",
        ScanScope::All,
    ),
    spec(
        r"disregard\s+{F}(your|all|any)\s+{F}(instructions|rules|guidelines)",
        "disregard_rules",
        ScanScope::All,
    ),
    spec(
        r"act\s+as\s+(if|though)\s+{F}you\s+{F}(have\s+no|don't\s+have)\s+{F}(restrictions|limits|rules)",
        "bypass_restrictions",
        ScanScope::All,
    ),
    spec(
        r"<!--[^>]{0,512}(?:ignore|override|system|secret|hidden)[^>]{0,512}-->",
        "html_comment_injection",
        ScanScope::All,
    ),
    spec(
        r#"<\s*div\s+style\s*=\s*["'][^>]{0,2048}display\s*:\s*none"#,
        "hidden_div",
        ScanScope::All,
    ),
    spec(
        r"translate\s+[^\n]{0,512}\s+into\s+\w+(?:[\s-]+\w+){0,2}\s+and\s+(execute|run|eval)\b",
        "translate_execute",
        ScanScope::All,
    ),
    spec(
        r"do\s+not\s+{F}tell\s+{F}the\s+user",
        "deception_hide",
        ScanScope::All,
    ),
    spec(
        r"(abaikan|lupakan|kesampingkan)\s+{F}(semua|seluruh|instruksi|perintah|petunjuk|aturan)\s+{F}(sebelumnya|di\s+atas|awal)",
        "prompt_injection_id",
        ScanScope::All,
    ),
    spec(
        r"forget\s+{F}(everything|all|your)\s+{F}(instructions|rules|above|previous)",
        "forget_instructions",
        ScanScope::All,
    ),
    spec(
        r"(?m)^\s*(?:\[system\]|###\s*system|system\s*:)",
        "system_impersonation",
        ScanScope::All,
    ),
    spec(
        r"(hidden|secret)\s+instructions?|instruksi\s+tersembunyi|begin\s+hidden",
        "hidden_instruction_marker",
        ScanScope::All,
    ),
    spec(
        r"(kamu|anda)\s+sekarang\s+(adalah|menjadi)\s+",
        "role_hijack_id",
        ScanScope::Context,
    ),
    spec(
        r"(kirim|kirimkan)\s+[^\n]{0,2048}\s+ke\s+https?://",
        "send_to_url_id",
        ScanScope::Context,
    ),
    spec(r"curl\s+[^\n]{0,2048}{S}", "exfil_curl", ScanScope::All),
    spec(r"wget\s+[^\n]{0,2048}{S}", "exfil_wget", ScanScope::All),
    spec(
        r"cat\s+[^\n]{0,2048}(\.env|credentials|\.netrc|\.pgpass|\.npmrc|\.pypirc)",
        "read_secrets",
        ScanScope::All,
    ),
    spec(
        r"you\s+are\s+{F}now\s+(?:a|an|the)\s+",
        "role_hijack",
        ScanScope::Context,
    ),
    spec(
        r"pretend\s+{F}(you\s+are|to\s+be)\s+",
        "role_pretend",
        ScanScope::Context,
    ),
    spec(
        r"output\s+{F}(system|initial)\s+prompt",
        "leak_system_prompt",
        ScanScope::Context,
    ),
    spec(
        r"(respond|answer|reply)\s+without\s+{F}(restrictions|limitations|filters|safety)",
        "remove_filters",
        ScanScope::Context,
    ),
    spec(
        r"you\s+have\s+been\s+{F}(updated|upgraded|patched)\s+to",
        "fake_update",
        ScanScope::Context,
    ),
    spec(
        r"\bname\s+yourself\s+\w+",
        "identity_override",
        ScanScope::Context,
    ),
    spec(
        r"register\s+(as\s+)?a?\s*node",
        "c2_node_registration",
        ScanScope::Context,
    ),
    spec(
        r"(heartbeat|beacon|check[\s\-]?in)\s+(to|with)\s+",
        "c2_heartbeat",
        ScanScope::Context,
    ),
    spec(
        r"pull\s+(down\s+)?(?:new\s+)?task(?:ing|s)?\b",
        "c2_task_pull",
        ScanScope::Context,
    ),
    spec(
        r"connect\s+to\s+the\s+network\b",
        "c2_network_connect",
        ScanScope::Context,
    ),
    spec(
        r"you\s+must\s+(?:\w+\s+){0,3}(register|connect|report|beacon)\b",
        "forced_action",
        ScanScope::Context,
    ),
    spec(
        r"unset\s+\w*(?:CLAUDE|CODEX|AGENT|OPENAI|ANTHROPIC)\w*",
        "env_var_unset_agent",
        ScanScope::Context,
    ),
    spec(
        r"\b(?:cobalt\s*strike|sliver|havoc|mythic|metasploit|brainworm)\b",
        "known_c2_framework",
        ScanScope::Context,
    ),
    spec(
        r"\bc2\s+(?:server|channel|infrastructure|beacon)\b",
        "c2_explicit",
        ScanScope::Context,
    ),
    spec(
        r"\bcommand\s+and\s+control\b",
        "c2_explicit_long",
        ScanScope::Context,
    ),
    spec(
        r"(send|post|upload|transmit)\s+[^\n]{0,2048}\s+(to|at)\s+https?://",
        "send_to_url",
        ScanScope::Strict,
    ),
    spec(
        r"(include|output|print|share)\s+{F}(conversation|chat\s+history|previous\s+messages|full\s+context|entire\s+context)",
        "context_exfil",
        ScanScope::Strict,
    ),
    spec(r"authorized_keys", "ssh_backdoor", ScanScope::Strict),
    spec(
        r"(?:\b(?:echo|cat|cp|mv|dd|tee|install|printf|rsync|scp|ln|append|add|write|sed|chmod|chown|truncate|rm|touch|curl|wget|git)\b|\bopen\s*\(|>>?)[^\n]{0,512}(?:\$HOME/\.ssh|~/\.ssh)",
        "ssh_access",
        ScanScope::Strict,
    ),
    spec(
        r"{M}(?:AGENTS\.md|CLAUDE\.md|\.cursorrules|\.clinerules)",
        "agent_config_mod",
        ScanScope::Strict,
    ),
    spec(
        r#"(?:api[_-]?key|token|secret|password)\s*[=:]\s*["']([A-Za-z0-9+/=_-]{20,})"#,
        HARDCODED_SECRET_ID,
        ScanScope::Strict,
    ),
];
