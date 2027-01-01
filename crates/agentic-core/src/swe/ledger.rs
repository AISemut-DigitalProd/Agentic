use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CycleRecord {
    pub cycle: u32,
    pub summary: String,
    pub files_touched: Vec<String>,
    pub verify_ok: bool,
    pub verify_digest: String,
    pub duration_ms: u64,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SweRunLedger {
    pub id: String,
    pub title: String,
    pub goal: String,
    pub workspace: String,
    #[serde(default)]
    pub repo_root: String,
    #[serde(default)]
    pub base_branch: String,
    #[serde(default)]
    pub branch: String,
    #[serde(default)]
    pub worktree_path: String,
    #[serde(default)]
    pub verify_cmd: String,
    #[serde(default = "default_max_cycles")]
    pub max_cycles: u32,
    #[serde(default = "default_max_minutes")]
    pub max_minutes: u64,
    pub status: String,
    pub current_cycle: u32,
    #[serde(default)]
    pub cycles: Vec<CycleRecord>,
    #[serde(default)]
    pub pr_url: String,
    #[serde(default)]
    pub last_error: String,
    pub created_at: u64,
    pub updated_at: u64,
}

fn default_max_cycles() -> u32 { 15 }
fn default_max_minutes() -> u64 { 60 }

impl SweRunLedger {
    pub fn new(id: String, title: String, goal: String, workspace: String, verify_cmd: String) -> Self {
        let now = now_secs();
        Self {
            id,
            title,
            goal,
            workspace,
            repo_root: String::new(),
            base_branch: String::new(),
            branch: String::new(),
            worktree_path: String::new(),
            verify_cmd,
            max_cycles: default_max_cycles(),
            max_minutes: default_max_minutes(),
            status: "queued".into(),
            current_cycle: 0,
            cycles: Vec::new(),
            pr_url: String::new(),
            last_error: String::new(),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn touch(&mut self) {
        self.updated_at = now_secs();
    }
}

#[derive(Debug, Clone)]
pub struct SweLedgerStore {
    root: PathBuf,
}

impl SweLedgerStore {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn path_for(&self, id: &str) -> Result<PathBuf, String> {
        let clean: String = id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
        if clean.is_empty() || clean != id {
            return Err("Invalid ledger run id.".into());
        }
        Ok(self.root.join(format!("{clean}.json")))
    }

    pub fn save(&self, ledger: &SweRunLedger) -> Result<(), String> {
        fs::create_dir_all(&self.root).map_err(|e| format!("Failed creating ledger dir: {e}"))?;
        let path = self.path_for(&ledger.id)?;
        let tmp = path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(ledger).map_err(|e| e.to_string())?;
        fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &path).map_err(|e| e.to_string())
    }

    pub fn load(&self, id: &str) -> Result<SweRunLedger, String> {
        let path = self.path_for(id)?;
        let raw = fs::read_to_string(&path).map_err(|e| format!("Cannot load ledger {id}: {e}"))?;
        serde_json::from_str(&raw).map_err(|e| format!("Corrupt ledger {id}: {e}"))
    }

    pub fn list(&self) -> Vec<SweRunLedger> {
        let Ok(entries) = fs::read_dir(&self.root) else { return Vec::new() };
        let mut out: Vec<SweRunLedger> = entries
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                if p.extension().and_then(|s| s.to_str()) != Some("json") { return None; }
                let raw = fs::read_to_string(&p).ok()?;
                serde_json::from_str(&raw).ok()
            })
            .collect();
        out.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        out
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        let path = self.path_for(id)?;
        if path.exists() {
            fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

pub fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn default_ledger_dir(data_root: &Path) -> PathBuf {
    data_root.join("swe_runs")
}
