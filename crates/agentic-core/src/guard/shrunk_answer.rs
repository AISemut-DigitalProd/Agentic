use super::verify::VerifyNag;
use crate::agent::AgentState;
use crate::ui_text::SHRUNK_ANSWER_GATE_LOG;

pub const SHRUNK_ANSWER_NAG: &str = "COMPLETE-ANSWER GATE: your new final answer is much shorter than the one you wrote before the last check. A check asks you to correct the answer, not to shorten it. Do not call any more tools. Write the full final answer again in the user's language, with every section, number and explanation of the earlier answer, corrected by what the check found and by the tool results since then.";
const SHRINK_DIVISOR: usize = 2;

fn answer_chars(answer: &str) -> usize {
    answer.trim().chars().count()
}

pub fn remember_rejected_answer(state: &mut AgentState, answer: &str) {
    let gates = &mut state.gates;
    gates.rejected_answer_chars = gates.rejected_answer_chars.max(answer_chars(answer));
}

pub fn shrunk_answer_gate(state: &mut AgentState, answer: &str) -> Option<VerifyNag> {
    let gates = &mut state.gates;
    if gates.shrunk || answer_chars(answer) * SHRINK_DIVISOR >= gates.rejected_answer_chars {
        return None;
    }
    gates.shrunk = true;
    Some(VerifyNag {
        message: SHRUNK_ANSWER_NAG.to_string(),
        log: SHRUNK_ANSWER_GATE_LOG,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG_ANSWER_CHARS: usize = 3000;

    #[test]
    fn much_shorter_rewrite_after_a_check_is_sent_back_once() {
        let mut state = AgentState::default();
        remember_rejected_answer(&mut state, &"x".repeat(LONG_ANSWER_CHARS));
        let summary = "Ringkasan singkat.";
        assert!(shrunk_answer_gate(&mut state, summary).is_some());
        assert!(shrunk_answer_gate(&mut state, summary).is_none());
    }

    #[test]
    fn similar_length_rewrite_passes() {
        let mut state = AgentState::default();
        remember_rejected_answer(&mut state, &"x".repeat(LONG_ANSWER_CHARS));
        let rewrite = "y".repeat(LONG_ANSWER_CHARS - 200);
        assert!(shrunk_answer_gate(&mut state, &rewrite).is_none());
    }

    #[test]
    fn first_answer_is_never_compared() {
        let mut state = AgentState::default();
        assert!(shrunk_answer_gate(&mut state, "Halo.").is_none());
    }
}
