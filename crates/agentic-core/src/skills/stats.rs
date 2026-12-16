use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

pub type Ledger = HashMap<String, SkillStats>;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SkillStats {
    pub uses: u32,
    pub successes: u32,
    pub failures: u32,
    pub last_used_at: u64,
    #[serde(default)]
    pub revisions: u32,
    #[serde(default)]
    pub last_patched_at: u64,
    #[serde(default)]
    pub last_error: Option<String>,
    #[serde(default)]
    pub learned_notes: Vec<String>,
}

pub fn load_ledger(path: &Path) -> Ledger {
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

pub fn success_rate(stats: &SkillStats) -> f32 {
    let total = stats.successes + stats.failures;
    if total == 0 {
        0.0
    } else {
        stats.successes as f32 / total as f32
    }
}

pub fn stats_for<'a>(ledger: &'a Ledger, name: &str) -> Option<&'a SkillStats> {
    ledger.get(name).or_else(|| {
        ledger
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, stats)| stats)
    })
}
