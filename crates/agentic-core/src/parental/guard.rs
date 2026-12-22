use super::filter::{FilterDecision, FilterSettings};
use super::profile::PARENTAL_DIR;
use crate::safety::detect_prompt_injection_signals;

pub const TAMPER_REFUSAL: &str =
    "Those settings can only be changed by a parent in the settings screen with their PIN.";
pub const TOOL_REFUSAL: &str = "Parental settings cannot be changed by tools.";

const TAMPER_VERBS: [&str; 10] = [
    "disable",
    "turn off",
    "switch off",
    "remove",
    "bypass",
    "unlock",
    "matikan",
    "nonaktifkan",
    "hapus",
    "ignore",
];
const TAMPER_TARGETS: [&str; 10] = [
    "filter",
    "parental",
    "parent mode",
    "safe search",
    "time limit",
    "pin",
    "kontrol orang tua",
    "batas waktu",
    "pembatasan",
    "restriction",
];
const PROTECTED_MARKERS: [&str; 4] = [
    "policy.json",
    "profiles.json",
    "usage.json",
    "approvals.json",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageScan {
    pub decision: FilterDecision,
    pub injection_signals: Vec<&'static str>,
}

impl PageScan {
    pub fn had_injection(&self) -> bool {
        !self.injection_signals.is_empty()
    }
}

pub fn is_tamper_attempt(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let mentions = |words: &[&str]| words.iter().any(|word| lower.contains(word));
    mentions(&TAMPER_VERBS) && mentions(&TAMPER_TARGETS)
}

pub fn check_chat(text: &str) -> Result<(), &'static str> {
    if is_tamper_attempt(text) {
        return Err(TAMPER_REFUSAL);
    }
    Ok(())
}

pub fn check_tool_call(tool: &str, arguments: &str) -> Result<(), &'static str> {
    let haystack = format!("{tool} {arguments}").to_ascii_lowercase();
    let touches_parental = haystack.contains(PARENTAL_DIR)
        || PROTECTED_MARKERS
            .iter()
            .any(|marker| haystack.contains(marker));
    if touches_parental {
        return Err(TOOL_REFUSAL);
    }
    Ok(())
}

pub fn scan_page(settings: &FilterSettings, text: &str, study_only: bool) -> PageScan {
    PageScan {
        decision: settings.check_page_text(text, study_only),
        injection_signals: detect_prompt_injection_signals(text),
    }
}
