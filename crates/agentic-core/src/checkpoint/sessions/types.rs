pub const SNIPPET_CHARS: usize = 220;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionHit {
    pub id: String,
    pub task: String,
    pub status: String,
    pub snippet: String,
    pub role: String,
    pub position: Option<usize>,
    pub at: u64,
    pub lineage: String,
    pub lineage_runs: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSummary {
    pub id: String,
    pub task: String,
    pub status: String,
    pub at: u64,
    pub lineage: String,
    pub lineage_runs: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionMessage {
    pub position: usize,
    pub role: String,
    pub text: String,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionView {
    pub id: String,
    pub task: String,
    pub status: String,
    pub at: u64,
    pub total: usize,
    pub messages: Vec<SessionMessage>,
    pub omitted: usize,
}
