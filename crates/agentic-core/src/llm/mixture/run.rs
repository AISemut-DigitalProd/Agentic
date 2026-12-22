use std::future::Future;

use futures_util::future::join_all;
use serde_json::{Value, json};

use super::config::MixtureConfig;
use super::stage::MixtureStage;

pub const NO_DRAFTS_ERROR: &str = "mixture: no proposer produced a draft";
pub const INACTIVE_ERROR: &str = "mixture: not enabled";
const DRAFT_SEPARATOR: &str = "\n\n";

pub trait MixtureCaller: Sync {
    fn call(
        &self,
        label: &str,
        messages: Vec<Value>,
    ) -> impl Future<Output = Result<String, String>> + Send;
}

fn user_message(content: String) -> Value {
    json!({"role": "user", "content": content})
}

fn render_drafts(drafts: &[String]) -> String {
    drafts
        .iter()
        .enumerate()
        .map(|(index, draft)| format!("--- Draft {} ---\n{}", index + 1, draft.trim()))
        .collect::<Vec<_>>()
        .join(DRAFT_SEPARATOR)
}

fn aggregator_messages(stage: MixtureStage, base: &[Value], drafts: &[String]) -> Vec<Value> {
    let mut messages = base.to_vec();
    messages.push(user_message(format!(
        "{}{}{}",
        stage.aggregator_instruction(),
        DRAFT_SEPARATOR,
        render_drafts(drafts)
    )));
    messages
}

async fn collect_drafts<C: MixtureCaller>(
    caller: &C,
    labels: &[String],
    messages: &[Value],
) -> Vec<String> {
    let calls = labels
        .iter()
        .map(|label| caller.call(label, messages.to_vec()));
    join_all(calls)
        .await
        .into_iter()
        .filter_map(Result::ok)
        .filter(|draft| !draft.trim().is_empty())
        .collect()
}

pub async fn run_mixture<C: MixtureCaller>(
    caller: &C,
    config: &MixtureConfig,
    stage: MixtureStage,
    messages: Vec<Value>,
) -> Result<String, String> {
    if !config.is_active() {
        return Err(INACTIVE_ERROR.into());
    }
    let mut proposer_messages = messages;
    proposer_messages.push(user_message(stage.proposer_instruction().to_string()));
    let drafts = collect_drafts(caller, &config.proposer_labels(), &proposer_messages).await;
    match drafts.as_slice() {
        [] => Err(NO_DRAFTS_ERROR.into()),
        [only] => Ok(only.clone()),
        _ => {
            let base = &proposer_messages[..proposer_messages.len() - 1];
            let merge = aggregator_messages(stage, base, &drafts);
            Ok(caller
                .call(&config.aggregator_label(), merge)
                .await
                .ok()
                .filter(|merged| !merged.trim().is_empty())
                .unwrap_or_else(|| drafts[0].clone()))
        }
    }
}
