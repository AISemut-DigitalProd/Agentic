use serde::{Deserialize, Serialize};

pub const MIN_PROPOSERS: usize = 2;
pub const MAX_PROPOSERS: usize = 3;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MixtureConfig {
    pub enabled: bool,
    pub proposers: Vec<String>,
    pub aggregator: String,
}

impl MixtureConfig {
    pub fn proposer_labels(&self) -> Vec<String> {
        let mut labels: Vec<String> = Vec::new();
        for label in self.proposers.iter().map(|label| label.trim()) {
            if !label.is_empty() && !labels.iter().any(|seen| seen == label) {
                labels.push(label.to_string());
            }
        }
        labels.truncate(MAX_PROPOSERS);
        labels
    }

    pub fn aggregator_label(&self) -> String {
        let aggregator = self.aggregator.trim();
        if !aggregator.is_empty() {
            return aggregator.to_string();
        }
        self.proposer_labels()
            .into_iter()
            .next()
            .unwrap_or_default()
    }

    pub fn is_active(&self) -> bool {
        self.enabled && self.proposer_labels().len() >= MIN_PROPOSERS
    }
}
