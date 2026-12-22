use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Column {
    Todo,
    Doing,
    Done,
    Blocked,
}

impl Column {
    pub const ALL: [Column; 4] = [Column::Todo, Column::Doing, Column::Done, Column::Blocked];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalStatus {
    Active,
    Completed,
    Archived,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceLink {
    pub run_id: String,
    pub step: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    pub id: String,
    pub title: String,
    pub detail: String,
    pub column: Column,
    pub evidence: Vec<EvidenceLink>,
    pub updated_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Goal {
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: GoalStatus,
    pub cards: Vec<Card>,
    pub created_at: u64,
    pub updated_at: u64,
}

impl Goal {
    pub fn cards_in(&self, column: Column) -> Vec<&Card> {
        self.cards
            .iter()
            .filter(|card| card.column == column)
            .collect()
    }

    pub fn is_finished(&self) -> bool {
        !self.cards.is_empty() && self.cards.iter().all(|card| card.column == Column::Done)
    }
}
