use super::money_amounts::{Amount, all_amounts, currency_amounts};
use super::verify::VerifyNag;
use crate::agent::AgentState;
use crate::ui_text::GROUNDED_NUMBERS_GATE_LOG;

pub const GROUNDED_NUMBERS_NAG: &str = "NUMBER CHECK: these prices or amounts in your final answer do not match any number from the tools or the user in this run: {amounts}. Do not guess values from the chart. Compute every figure you quote (for example each phase's opening, closing, low and high, averages and volumes, with the right unit such as billion) in `execute_python` from the fetched data, print them, then rewrite the full final answer using only printed values. If a figure cannot be computed, remove it.";
const AMOUNTS_PLACEHOLDER: &str = "{amounts}";
const AMOUNT_SEPARATOR: &str = ", ";
const MAX_LISTED_AMOUNTS: usize = 8;
const ASSISTANT_ROLE: &str = "assistant";
const SYSTEM_ROLE: &str = "system";
const EVIDENCE_SEPARATOR: &str = "\n";

fn evidence_text(state: &AgentState) -> String {
    state
        .messages
        .iter()
        .filter(|message| {
            let role = message["role"].as_str().unwrap_or_default();
            role != ASSISTANT_ROLE && role != SYSTEM_ROLE
        })
        .filter_map(|message| message["content"].as_str())
        .chain(state.obs_store.contents())
        .collect::<Vec<_>>()
        .join(EVIDENCE_SEPARATOR)
}

fn is_grounded(amount: &Amount, evidence: &[f64]) -> bool {
    evidence
        .iter()
        .any(|known| (known - amount.value).abs() <= amount.tolerance)
}

pub fn ungrounded_amounts(evidence_text: &str, answer: &str) -> Vec<String> {
    let evidence = all_amounts(evidence_text);
    let mut missing: Vec<String> = Vec::new();
    for amount in currency_amounts(answer) {
        if !is_grounded(&amount, &evidence) && !missing.contains(&amount.text) {
            missing.push(amount.text);
        }
    }
    missing
}

fn used_tools(state: &AgentState) -> bool {
    !state.succeeded_tool_names.is_empty()
}

pub fn grounded_numbers_gate(state: &mut AgentState, summary: &str) -> Option<VerifyNag> {
    if state.gates.numbers || !used_tools(state) {
        return None;
    }
    let missing = ungrounded_amounts(&evidence_text(state), summary);
    if missing.is_empty() {
        return None;
    }
    state.gates.numbers = true;
    let listed: Vec<String> = missing.into_iter().take(MAX_LISTED_AMOUNTS).collect();
    Some(VerifyNag {
        message: GROUNDED_NUMBERS_NAG.replace(AMOUNTS_PLACEHOLDER, &listed.join(AMOUNT_SEPARATOR)),
        log: GROUNDED_NUMBERS_GATE_LOG,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const TOOL_OUTPUT: &str = "\"start_price\": 60139.33272289616, \"low_price\": 41334.39356005392, \"volume\": 116000000000.5";

    fn state_with_output(output: &str) -> AgentState {
        let mut state = AgentState::default();
        state.succeeded_tool_names.push("execute_python".into());
        state
            .messages
            .push(json!({"role": "tool", "content": output}));
        state
    }

    #[test]
    fn quoted_tool_values_pass() {
        let mut state = state_with_output(TOOL_OUTPUT);
        let answer = "Dari $60,139.33 turun ke $41,334 (sekitar $60K), volume $116 miliar.";
        assert!(grounded_numbers_gate(&mut state, answer).is_none());
    }

    #[test]
    fn invented_or_wrong_unit_values_are_sent_back_once() {
        let mut state = state_with_output(TOOL_OUTPUT);
        let answer = "Naik dari $44,120 ke $50,944, volume ~$116M.";
        let nag = grounded_numbers_gate(&mut state, answer).expect("nag");
        assert!(nag.message.contains("$44,120"));
        assert!(nag.message.contains("$116M"));
        assert!(grounded_numbers_gate(&mut state, answer).is_none());
    }

    #[test]
    fn values_moved_to_the_observation_store_still_count() {
        let mut state = state_with_output(
            "[obs#1] CoinGecko prices … Full result: recall_observation(id=\"obs#1\").",
        );
        state.obs_store.insert(TOOL_OUTPUT.to_string());
        assert!(grounded_numbers_gate(&mut state, "Terendah $41,334.39.").is_none());
    }

    #[test]
    fn answers_without_tools_are_not_checked() {
        let mut state = AgentState::default();
        assert!(grounded_numbers_gate(&mut state, "Harganya $999.").is_none());
    }
}
