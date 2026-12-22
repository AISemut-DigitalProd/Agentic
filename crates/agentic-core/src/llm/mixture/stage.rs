#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MixtureStage {
    Plan,
    Verify,
}

const PLAN_PROPOSER_INSTRUCTION: &str = "Draft a concise numbered plan for the task above. Name the concrete steps and what evidence will prove each one done. Do not call tools and do not start executing.";
const VERIFY_PROPOSER_INSTRUCTION: &str = "Review the work done so far against the task above. List what is proven complete, what is unproven or wrong, and any remaining risk. Be specific and brief. Do not call tools.";
const PLAN_AGGREGATOR_INSTRUCTION: &str = "Merge the draft plans below into one best plan. Keep steps that appear in several drafts, resolve conflicts, drop redundancy, and answer with the numbered plan only.";
const VERIFY_AGGREGATOR_INSTRUCTION: &str = "Merge the independent reviews below into one verdict. Keep findings that appear in several reviews, resolve conflicts, and answer with a short list of what is verified and what still needs proof.";
const PLAN_INJECTION_HEADER: &str =
    "COMMITTEE PLAN (merged from several models; follow it unless the task changes):";
const VERIFY_INJECTION_HEADER: &str = "COMMITTEE REVIEW (merged from several models; fix any gap it names, otherwise call done again):";
const PLAN_PENDING_OBSERVATION: &str = "ok: committee plan in progress";
const VERIFY_PENDING_OBSERVATION: &str =
    "ok: committee verification in progress; wait for the merged review, then call done again";

impl MixtureStage {
    pub fn proposer_instruction(self) -> &'static str {
        match self {
            Self::Plan => PLAN_PROPOSER_INSTRUCTION,
            Self::Verify => VERIFY_PROPOSER_INSTRUCTION,
        }
    }

    pub fn aggregator_instruction(self) -> &'static str {
        match self {
            Self::Plan => PLAN_AGGREGATOR_INSTRUCTION,
            Self::Verify => VERIFY_AGGREGATOR_INSTRUCTION,
        }
    }

    pub fn injection_header(self) -> &'static str {
        match self {
            Self::Plan => PLAN_INJECTION_HEADER,
            Self::Verify => VERIFY_INJECTION_HEADER,
        }
    }

    pub fn pending_observation(self) -> &'static str {
        match self {
            Self::Plan => PLAN_PENDING_OBSERVATION,
            Self::Verify => VERIFY_PENDING_OBSERVATION,
        }
    }
}
