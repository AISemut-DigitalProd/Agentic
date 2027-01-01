use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::orchestration::parse_mentions;

const MAX_BUS_MESSAGES: usize = 150;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BotRoutine {
    pub id: String,
    pub name: String,
    pub cron_expr: String,
    pub prompt: String,
    pub target_channel: String,
    pub enabled: bool,
    #[serde(default)]
    pub last_run_at: u64,
    #[serde(default)]
    pub last_success_at: u64,
    #[serde(default)]
    pub last_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BotProfile {
    pub id: String,
    pub name: String,
    pub role: String,
    pub model: String,
    pub cli_delegate: String,
    pub bot_mode_24_7: bool,
    pub channels: Vec<String>,
    #[serde(default)]
    pub routines: Vec<BotRoutine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BotBusMessage {
    pub id: u64,
    pub from_bot: String,
    pub to_bots: Vec<String>,
    pub channel: String,
    pub body: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MultiBotState {
    pub profiles: Vec<BotProfile>,
    pub bus: Vec<BotBusMessage>,
    pub next_msg_id: u64,
}

pub struct MultiBotStore {
    root: PathBuf,
}

impl MultiBotStore {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn state_file(&self) -> PathBuf {
        self.root.join("multi_bots.json")
    }

    pub fn profile_home(&self, id: &str) -> PathBuf {
        self.root.join("bot_profiles").join(sanitize_bot_id(id))
    }

    pub fn acquire_lock(&self, id: &str) -> Result<PathBuf, String> {
        let dir = self.profile_home(id);
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let lock = dir.join("bot.lock");
        let pid = std::process::id().to_string();
        if lock.exists() {
            let existing = fs::read_to_string(&lock).unwrap_or_default();
            if existing.trim() == pid {
                return Ok(lock);
            }
        }
        fs::write(&lock, pid).map_err(|e| format!("lock write failed: {e}"))?;
        Ok(lock)
    }

    pub fn release_lock(&self, id: &str) {
        let lock = self.profile_home(id).join("bot.lock");
        if lock.exists() {
            let _ = fs::remove_file(lock);
        }
    }

    pub fn load(&self) -> MultiBotState {
        self.try_load().unwrap_or_default()
    }

    fn try_load(&self) -> Result<MultiBotState, String> {
        let mut state: MultiBotState = match fs::read_to_string(self.state_file()) {
            Ok(data) => serde_json::from_str(&data).map_err(|e| e.to_string())?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => MultiBotState::default(),
            Err(e) => return Err(e.to_string()),
        };
        if state.profiles.is_empty() {
            state.profiles.push(BotProfile {
                id: "mochi-main".into(),
                name: "Mochi Main".into(),
                role: "orchestrator".into(),
                model: String::new(),
                cli_delegate: String::new(),
                bot_mode_24_7: false,
                channels: vec!["telegram".into(), "imessage".into()],
                routines: Vec::new(),
            });
        }
        Ok(state)
    }

    pub fn update<T>(
        &self,
        edit: impl FnOnce(&mut MultiBotState) -> Result<T, String>,
    ) -> Result<T, String> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut state = self.try_load()?;
        let result = edit(&mut state)?;
        self.save(&state)?;
        Ok(result)
    }

    pub fn save(&self, state: &MultiBotState) -> Result<(), String> {
        fs::create_dir_all(&self.root).map_err(|e| e.to_string())?;
        let bytes = serde_json::to_vec_pretty(state).map_err(|e| e.to_string())?;
        let tmp = self
            .root
            .join(format!("multi_bots.{}.tmp", std::process::id()));
        fs::write(&tmp, bytes)
            .and_then(|_| fs::rename(&tmp, self.state_file()))
            .map_err(|e| e.to_string())
    }

    pub fn upsert_profile(&self, mut profile: BotProfile) -> Result<MultiBotState, String> {
        profile.id = sanitize_bot_id(&profile.id);
        if profile.id.is_empty() {
            return Err("Bot profile ID is required.".into());
        }
        self.update(|state| {
            if let Some(pos) = state.profiles.iter().position(|p| p.id == profile.id) {
                state.profiles[pos] = profile;
            } else {
                state.profiles.push(profile);
            }
            Ok(state.clone())
        })
    }

    pub fn remove_profile(&self, id: &str) -> Result<MultiBotState, String> {
        self.update(|state| {
            state.profiles.retain(|p| p.id != id);
            self.release_lock(id);
            Ok(state.clone())
        })
    }

    pub fn post_bus(
        &self,
        from: &str,
        to_explicit: &str,
        channel: &str,
        body: &str,
    ) -> Result<BotBusMessage, String> {
        self.update(|state| {
            state.next_msg_id += 1;
            let mut targets = parse_mentions(body);
            let clean_to = sanitize_bot_id(to_explicit);
            if !clean_to.is_empty() && !targets.contains(&clean_to) {
                targets.insert(0, clean_to);
            }
            let msg = BotBusMessage {
                id: state.next_msg_id,
                from_bot: sanitize_bot_id(from),
                to_bots: targets,
                channel: channel.trim().to_string(),
                body: body.trim().to_string(),
                timestamp: now_epoch(),
            };
            state.bus.push(msg.clone());
            if state.bus.len() > MAX_BUS_MESSAGES {
                let drop_n = state.bus.len() - MAX_BUS_MESSAGES;
                state.bus.drain(..drop_n);
            }
            Ok(msg)
        })
    }
}

pub fn sanitize_bot_id(raw: &str) -> String {
    raw.trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(32)
        .collect()
}

fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub fn default_multi_bot_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("hermes_hub")
}
