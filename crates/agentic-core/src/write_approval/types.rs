use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Subsystem {
    Memory,
    Skills,
}

impl Subsystem {
    pub const ALL: [Subsystem; 2] = [Subsystem::Memory, Subsystem::Skills];

    pub fn as_str(self) -> &'static str {
        match self {
            Subsystem::Memory => "memory",
            Subsystem::Skills => "skills",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WriteOrigin {
    Foreground,
    BackgroundReview,
}

impl WriteOrigin {
    pub fn is_background(self) -> bool {
        self == WriteOrigin::BackgroundReview
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingWrite {
    pub id: String,
    pub subsystem: Subsystem,
    pub action: String,
    pub summary: String,
    pub origin: WriteOrigin,
    pub created_at: u64,
    pub payload: Value,
}
