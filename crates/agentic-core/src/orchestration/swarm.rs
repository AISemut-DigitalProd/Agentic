use std::collections::HashSet;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::workflow::WorkflowRunReport;

const MAX_MESSAGES: usize = 120;
const MAX_SUBAGENTS: usize = 40;
const MAX_WORKFLOWS: usize = 20;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmMember {
    pub name: String,
    pub role: String,
    pub model: String,
    pub state: String,
    pub brief: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmMessage {
    pub id: u64,
    pub from: String,
    pub to: Vec<String>,
    pub body: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubagentRunRecord {
    pub id: String,
    pub role: String,
    pub goal: String,
    pub model: String,
    pub state: String,
    pub worktree: String,
    pub output: String,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SwarmSnapshot {
    pub title: String,
    pub members: Vec<SwarmMember>,
    pub messages: Vec<SwarmMessage>,
}

#[derive(Debug, Default)]
pub struct SwarmBoard {
    title: String,
    next_msg: u64,
    members: Vec<SwarmMember>,
    messages: Vec<SwarmMessage>,
}

impl SwarmBoard {
    pub fn set_title(&mut self, title: &str) { self.title = title.trim().to_string(); }

    pub fn add_member(&mut self, name: &str, role: &str, model: &str, brief: &str) -> Result<SwarmMember, String> {
        let clean = normalize_name(name);
        if clean.is_empty() { return Err("Worker name is required.".into()); }
        if self.members.iter().any(|m| m.name == clean && m.state != "killed") {
            return Err(format!("Worker '{clean}' already exists."));
        }
        let member = SwarmMember {
            name: clean.clone(),
            role: if role.trim().is_empty() { "worker".into() } else { role.trim().into() },
            model: model.trim().into(),
            state: "waiting".into(),
            brief: brief.trim().into(),
        };
        self.members.retain(|m| m.name != clean);
        self.members.push(member.clone());
        self.post("coordinator", &format!("@{clean} [{}]: {}", member.role, member.brief));
        Ok(member)
    }

    pub fn set_state(&mut self, name: &str, state: &str) {
        if let Some(m) = self.members.iter_mut().find(|m| m.name == name) { m.state = state.to_string(); }
    }

    pub fn kill_member(&mut self, name: &str) -> Result<(), String> {
        let Some(m) = self.members.iter_mut().find(|m| m.name == name) else {
            return Err(format!("Worker '{name}' not found."));
        };
        m.state = "killed".into();
        self.post("coordinator", &format!("Killed worker @{name}."));
        Ok(())
    }

    pub fn post(&mut self, from: &str, body: &str) -> SwarmMessage {
        self.next_msg += 1;
        let msg = SwarmMessage {
            id: self.next_msg,
            from: from.trim().to_string(),
            to: parse_mentions(body),
            body: body.trim().to_string(),
            timestamp: now_epoch(),
        };
        self.messages.push(msg.clone());
        if self.messages.len() > MAX_MESSAGES {
            let excess = self.messages.len() - MAX_MESSAGES;
            self.messages.drain(..excess);
        }
        msg
    }

    pub fn live_member(&self, name: &str) -> Option<SwarmMember> {
        self.members.iter().find(|m| m.name == name && m.state != "killed").cloned()
    }

    pub fn clear(&mut self) {
        self.title.clear();
        self.members.clear();
        self.messages.clear();
    }

    pub fn snapshot(&self) -> SwarmSnapshot {
        SwarmSnapshot { title: self.title.clone(), members: self.members.clone(), messages: self.messages.clone() }
    }
}

pub fn parse_mentions(body: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for tok in body.split_whitespace() {
        if let Some(rest) = tok.strip_prefix('@') {
            let clean: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect::<String>()
                .to_ascii_lowercase();
            if !clean.is_empty() && seen.insert(clean.clone()) { out.push(clean); }
        }
    }
    out
}

fn normalize_name(raw: &str) -> String {
    raw.trim().to_ascii_lowercase().chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(24)
        .collect()
}

fn now_epoch() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[derive(Default)]
pub struct OrchestrationHub {
    pub swarm: Mutex<SwarmBoard>,
    pub subagents: Mutex<Vec<SubagentRunRecord>>,
    pub workflows: Mutex<Vec<WorkflowRunReport>>,
    seq: Mutex<u64>,
}

impl OrchestrationHub {
    pub fn global() -> &'static Arc<OrchestrationHub> {
        static HUB: OnceLock<Arc<OrchestrationHub>> = OnceLock::new();
        HUB.get_or_init(|| Arc::new(OrchestrationHub::default()))
    }

    pub fn next_id(&self, prefix: &str) -> String {
        let mut s = self.seq.lock().unwrap_or_else(|e| e.into_inner());
        *s += 1;
        format!("{prefix}-{}", *s)
    }

    pub fn upsert_subagent(&self, rec: SubagentRunRecord) {
        let mut list = self.subagents.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(pos) = list.iter().position(|x| x.id == rec.id) {
            list[pos] = rec;
        } else {
            list.insert(0, rec);
            if list.len() > MAX_SUBAGENTS { list.truncate(MAX_SUBAGENTS); }
        }
    }

    pub fn push_workflow(&self, report: WorkflowRunReport) {
        let mut list = self.workflows.lock().unwrap_or_else(|e| e.into_inner());
        list.insert(0, report);
        if list.len() > MAX_WORKFLOWS { list.truncate(MAX_WORKFLOWS); }
    }
}
