use std::env;
use std::path::{Path, PathBuf};

pub const APP_DIR_NAME: &str = "aisemut-agentic";
const DATA_HOME_ENV: &str = "XDG_DATA_HOME";
const CONFIG_HOME_ENV: &str = "XDG_CONFIG_HOME";
const HOME_ENV: &str = "HOME";
#[cfg(target_os = "macos")]
const DATA_FALLBACK: &str = "Library/Application Support";
#[cfg(not(target_os = "macos"))]
const DATA_FALLBACK: &str = ".local/share";
#[cfg(target_os = "macos")]
const CONFIG_FALLBACK: &str = "Library/Application Support";
#[cfg(not(target_os = "macos"))]
const CONFIG_FALLBACK: &str = ".config";
const TEST_DATA_DIR: &str = "data";
const TEST_CONFIG_DIR: &str = "config";
const SETTINGS_FILE: &str = "settings.json";
const SECRETS_FILE: &str = "secrets.json";
const SESSION_FILE: &str = "session.json";
const ACCOUNTS_FILE: &str = "accounts.json";
const APPROVALS_FILE: &str = "approvals.json";
const AUDIT_FILE: &str = "audit.jsonl";
const EVIDENCE_DIR: &str = "agent-evidence";
const REPLAY_DIR: &str = "agent-replay";
const SHADOW_DIR: &str = "agent-shadow";
const RUNS_DIR: &str = "agent-runs";
const SKILLS_DIR: &str = "skills";
const SKILL_LEDGER_FILE: &str = "skill_ledger.json";
const TOKEN_STATS_FILE: &str = "token-stats.json";
const MCP_FILE: &str = "mcp.json";
const WORKSPACE_DIR: &str = "workspace";
const SITE_NOTES_DIR: &str = "site-notes";
const ARTIFACTS_DIR: &str = "artifacts";
const SESSION_WORKSPACES_DIR: &str = "workspaces";
const HARNESS_LIBRARY_FILE: &str = "harness/library.json";
const SCHEDULES_FILE: &str = "agent_schedules.json";
const WATCHES_FILE: &str = "agent_watches.json";
const GOALS_FILE: &str = "goals.json";
const HOT_BOOKMARKS_FILE: &str = "hotbookmarks.json";
const THREADS_DIR: &str = "agent-threads";
const PROMPT_HISTORY_FILE: &str = "agent-history.jsonl";
const CHAT_LOG_FILE: &str = "agent-chat.jsonl";
const EGRESS_POLICY_FILE: &str = "egress-policy.json";
const SHELL_HOOKS_FILE: &str = "shell-hooks.json";
const PENDING_WRITES_DIR: &str = "write-approval";
const GATEWAY_INBOX_DIR: &str = "gateway-inbox";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub config_dir: PathBuf,
}

impl AppPaths {
    pub fn from_env() -> Self {
        Self {
            data_dir: xdg_base(DATA_HOME_ENV, DATA_FALLBACK).join(APP_DIR_NAME),
            config_dir: xdg_base(CONFIG_HOME_ENV, CONFIG_FALLBACK).join(APP_DIR_NAME),
        }
    }

    pub fn at(root: &Path) -> Self {
        Self {
            data_dir: root.join(TEST_DATA_DIR),
            config_dir: root.join(TEST_CONFIG_DIR),
        }
    }

    pub fn settings_file(&self) -> PathBuf {
        self.data_dir.join(SETTINGS_FILE)
    }

    pub fn secrets_file(&self) -> PathBuf {
        self.data_dir.join(SECRETS_FILE)
    }

    pub fn session_file(&self) -> PathBuf {
        self.data_dir.join(SESSION_FILE)
    }

    pub fn accounts_file(&self) -> PathBuf {
        self.data_dir.join(ACCOUNTS_FILE)
    }

    pub fn approvals_file(&self) -> PathBuf {
        self.data_dir.join(APPROVALS_FILE)
    }

    pub fn audit_file(&self) -> PathBuf {
        self.data_dir.join(AUDIT_FILE)
    }

    pub fn token_stats_file(&self) -> PathBuf {
        self.data_dir.join(TOKEN_STATS_FILE)
    }

    pub fn replay_dir(&self) -> PathBuf {
        self.data_dir.join(REPLAY_DIR)
    }

    pub fn shadow_dir(&self) -> PathBuf {
        self.data_dir.join(SHADOW_DIR)
    }

    pub fn runs_dir(&self) -> PathBuf {
        self.data_dir.join(RUNS_DIR)
    }

    pub fn memory_dir(&self) -> PathBuf {
        self.data_dir.clone()
    }

    pub fn skills_dir(&self) -> PathBuf {
        self.data_dir.join(SKILLS_DIR)
    }

    pub fn skill_ledger_file(&self) -> PathBuf {
        self.data_dir.join(SKILL_LEDGER_FILE)
    }

    pub fn mcp_file(&self) -> PathBuf {
        self.config_dir.join(MCP_FILE)
    }

    pub fn evidence_dir(&self) -> PathBuf {
        self.data_dir.join(EVIDENCE_DIR)
    }

    pub fn workspace_dir(&self) -> PathBuf {
        self.data_dir.join(WORKSPACE_DIR)
    }

    pub fn site_notes_dir(&self) -> PathBuf {
        self.data_dir.join(SITE_NOTES_DIR)
    }

    pub fn artifacts_dir(&self) -> PathBuf {
        self.data_dir.join(ARTIFACTS_DIR)
    }

    pub fn workspaces_dir(&self) -> PathBuf {
        self.data_dir.join(SESSION_WORKSPACES_DIR)
    }

    pub fn harness_library_file(&self) -> PathBuf {
        self.data_dir.join(HARNESS_LIBRARY_FILE)
    }

    pub fn goals_file(&self) -> PathBuf {
        self.data_dir.join(GOALS_FILE)
    }

    pub fn schedules_file(&self) -> PathBuf {
        self.data_dir.join(SCHEDULES_FILE)
    }

    pub fn watches_file(&self) -> PathBuf {
        self.data_dir.join(WATCHES_FILE)
    }

    pub fn hot_bookmarks_file(&self) -> PathBuf {
        self.data_dir.join(HOT_BOOKMARKS_FILE)
    }

    pub fn threads_dir(&self) -> PathBuf {
        self.data_dir.join(THREADS_DIR)
    }

    pub fn prompt_history_file(&self) -> PathBuf {
        self.data_dir.join(PROMPT_HISTORY_FILE)
    }

    pub fn chat_log_file(&self) -> PathBuf {
        self.data_dir.join(CHAT_LOG_FILE)
    }

    pub fn egress_policy_file(&self) -> PathBuf {
        self.data_dir.join(EGRESS_POLICY_FILE)
    }

    pub fn shell_hooks_file(&self) -> PathBuf {
        self.config_dir.join(SHELL_HOOKS_FILE)
    }

    pub fn pending_writes_dir(&self) -> PathBuf {
        self.data_dir.join(PENDING_WRITES_DIR)
    }

    pub fn gateway_inbox_dir(&self) -> PathBuf {
        self.data_dir.join(GATEWAY_INBOX_DIR)
    }
}

fn xdg_base(variable: &str, fallback: &str) -> PathBuf {
    match env::var_os(variable) {
        Some(value) if !value.is_empty() => PathBuf::from(value),
        _ => home_dir().join(fallback),
    }
}

pub fn home_dir() -> PathBuf {
    env::var_os(HOME_ENV).map(PathBuf::from).unwrap_or_default()
}
