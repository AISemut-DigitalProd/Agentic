pub struct CliAgentMeta {
    pub id: &'static str,
    pub label: &'static str,
    pub model_label: &'static str,
    pub default_bin: &'static str,
    pub color_hex: u32,
    pub hint: &'static str,
}

pub const CLI_AGENTS: [CliAgentMeta; 6] = [
    CliAgentMeta {
        id: "claude",
        label: "Claude CLI",
        model_label: "CLI · Claude",
        default_bin: "claude",
        color_hex: 0xD97757,
        hint: "claude -p <prompt>",
    },
    CliAgentMeta {
        id: "antigravity",
        label: "Antigravity CLI",
        model_label: "CLI · Antigravity",
        default_bin: "agy",
        color_hex: 0x4285F4,
        hint: "agy -p <prompt> --output-format text",
    },
    CliAgentMeta {
        id: "kilo",
        label: "Kilo CLI",
        model_label: "CLI · Kilo",
        default_bin: "kilo",
        color_hex: 0x16A34A,
        hint: "kilo run <prompt>",
    },
    CliAgentMeta {
        id: "hermes",
        label: "Hermes CLI",
        model_label: "CLI · Hermes",
        default_bin: "hermes",
        color_hex: 0x6366F1,
        hint: "hermes chat -q <prompt>",
    },
    CliAgentMeta {
        id: "codex",
        label: "Codex CLI",
        model_label: "CLI · Codex",
        default_bin: "codex",
        color_hex: 0x0EA5E9,
        hint: "codex exec --skip-git-repo-check --color never <prompt>",
    },
    CliAgentMeta {
        id: "opencode",
        label: "OpenCode CLI",
        model_label: "CLI · OpenCode",
        default_bin: "opencode",
        color_hex: 0x27272A,
        hint: "opencode run --standalone --archived <prompt>",
    },
];

pub fn meta(id: &str) -> Option<&'static CliAgentMeta> {
    let wanted = id.trim().to_lowercase();
    CLI_AGENTS.iter().find(|agent| agent.id == wanted)
}
