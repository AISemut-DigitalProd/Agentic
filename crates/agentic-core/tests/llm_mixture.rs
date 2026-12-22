use std::collections::HashMap;

use agentic_core::llm::{
    INACTIVE_ERROR, MAX_PROPOSERS, MixtureCaller, MixtureConfig, MixtureStage, NO_DRAFTS_ERROR,
    run_mixture,
};
use agentic_core::settings::AgentSettings;
use serde_json::{Value, json};

const PROPOSER_A: &str = "alpha";
const PROPOSER_B: &str = "beta";
const PROPOSER_C: &str = "gamma";
const PROPOSER_D: &str = "delta";
const AGGREGATOR: &str = "judge";
const DRAFT_A: &str = "plan from alpha";
const DRAFT_B: &str = "plan from beta";
const MERGED: &str = "merged plan";
const FAILURE: &str = "model down";

struct FakeCaller {
    outcomes: HashMap<&'static str, Result<String, String>>,
}

impl FakeCaller {
    fn new(outcomes: &[(&'static str, Result<&str, &str>)]) -> Self {
        Self {
            outcomes: outcomes
                .iter()
                .map(|(label, outcome)| {
                    let owned = match outcome {
                        Ok(text) => Ok((*text).to_string()),
                        Err(text) => Err((*text).to_string()),
                    };
                    (*label, owned)
                })
                .collect(),
        }
    }
}

impl MixtureCaller for FakeCaller {
    async fn call(&self, label: &str, _messages: Vec<Value>) -> Result<String, String> {
        self.outcomes
            .get(label)
            .cloned()
            .unwrap_or_else(|| Err(FAILURE.into()))
    }
}

fn config(proposers: &[&str]) -> MixtureConfig {
    MixtureConfig {
        enabled: true,
        proposers: proposers.iter().map(|label| (*label).to_string()).collect(),
        aggregator: AGGREGATOR.into(),
    }
}

fn history() -> Vec<Value> {
    vec![json!({"role": "user", "content": "task"})]
}

#[tokio::test]
async fn merges_drafts_through_the_aggregator() {
    let caller = FakeCaller::new(&[
        (PROPOSER_A, Ok(DRAFT_A)),
        (PROPOSER_B, Ok(DRAFT_B)),
        (AGGREGATOR, Ok(MERGED)),
    ]);
    let result = run_mixture(
        &caller,
        &config(&[PROPOSER_A, PROPOSER_B]),
        MixtureStage::Plan,
        history(),
    )
    .await;
    assert_eq!(result, Ok(MERGED.to_string()));
}

#[tokio::test]
async fn single_surviving_draft_is_used_directly() {
    let caller = FakeCaller::new(&[
        (PROPOSER_A, Err(FAILURE)),
        (PROPOSER_B, Ok(DRAFT_B)),
        (AGGREGATOR, Ok(MERGED)),
    ]);
    let result = run_mixture(
        &caller,
        &config(&[PROPOSER_A, PROPOSER_B]),
        MixtureStage::Verify,
        history(),
    )
    .await;
    assert_eq!(result, Ok(DRAFT_B.to_string()));
}

#[tokio::test]
async fn all_proposers_failing_reports_no_drafts() {
    let caller = FakeCaller::new(&[(PROPOSER_A, Err(FAILURE)), (PROPOSER_B, Err(FAILURE))]);
    let result = run_mixture(
        &caller,
        &config(&[PROPOSER_A, PROPOSER_B]),
        MixtureStage::Plan,
        history(),
    )
    .await;
    assert_eq!(result, Err(NO_DRAFTS_ERROR.to_string()));
}

#[tokio::test]
async fn failing_aggregator_falls_back_to_first_draft() {
    let caller = FakeCaller::new(&[
        (PROPOSER_A, Ok(DRAFT_A)),
        (PROPOSER_B, Ok(DRAFT_B)),
        (AGGREGATOR, Err(FAILURE)),
    ]);
    let result = run_mixture(
        &caller,
        &config(&[PROPOSER_A, PROPOSER_B]),
        MixtureStage::Plan,
        history(),
    )
    .await;
    assert_eq!(result, Ok(DRAFT_A.to_string()));
}

#[tokio::test]
async fn disabled_or_undersized_config_is_inactive() {
    let caller = FakeCaller::new(&[(PROPOSER_A, Ok(DRAFT_A))]);
    let disabled = MixtureConfig {
        enabled: false,
        ..config(&[PROPOSER_A, PROPOSER_B])
    };
    let undersized = config(&[PROPOSER_A]);
    for candidate in [disabled, undersized] {
        let result = run_mixture(&caller, &candidate, MixtureStage::Plan, history()).await;
        assert_eq!(result, Err(INACTIVE_ERROR.to_string()));
    }
}

#[test]
fn proposer_list_is_capped_and_deduplicated() {
    let crowded = config(&[PROPOSER_A, PROPOSER_A, PROPOSER_B, PROPOSER_C, PROPOSER_D]);
    assert_eq!(crowded.proposer_labels().len(), MAX_PROPOSERS);
}

#[test]
fn mixture_is_off_by_default() {
    let defaults = MixtureConfig::default();
    assert!(!defaults.enabled);
    assert!(!defaults.is_active());
    assert_eq!(AgentSettings::default().agent_mixture, defaults);
}
