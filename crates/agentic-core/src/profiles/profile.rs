use serde::{Deserialize, Serialize};

use super::error::ProfileError;

pub const MAX_ID_LEN: usize = 48;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentProfileKind {
    Personal,
    Work,
    Child,
    Parent,
}

impl AgentProfileKind {
    pub fn browser_session_scope(self) -> &'static str {
        match self {
            Self::Work => "work",
            Self::Child => "child",
            Self::Personal | Self::Parent => "personal",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentProfile {
    pub id: String,
    pub display_name: String,
    pub kind: AgentProfileKind,
}

impl AgentProfile {
    pub fn new(id: &str, display_name: &str, kind: AgentProfileKind) -> Result<Self, ProfileError> {
        validate_id(id)?;
        let display_name = display_name.trim();
        if display_name.is_empty() {
            return Err(ProfileError::InvalidName);
        }
        Ok(Self {
            id: id.to_string(),
            display_name: display_name.to_string(),
            kind,
        })
    }
}

pub fn validate_id(id: &str) -> Result<(), ProfileError> {
    let allowed = |character: char| {
        character.is_ascii_lowercase()
            || character.is_ascii_digit()
            || character == '-'
            || character == '_'
    };
    let valid = !id.is_empty() && id.len() <= MAX_ID_LEN && id.chars().all(allowed);
    if valid {
        Ok(())
    } else {
        Err(ProfileError::InvalidId)
    }
}
