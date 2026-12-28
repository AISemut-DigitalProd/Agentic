use crate::ui_text::{
    DOCTOR_FIX_API_KEY, DOCTOR_FIX_BROWSER, DOCTOR_FIX_BUBBLEWRAP, DOCTOR_FIX_OLLAMA,
    DOCTOR_FIX_TESSERACT, DOCTOR_FIX_WHISPER, localize,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    Passed,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixKind {
    InstallWhisper,
    InstallTesseract,
    InstallBubblewrap,
    InstallOllama,
    ReplaceApiKey,
    ReconnectBrowser,
}

impl FixKind {
    pub fn description(self) -> &'static str {
        localize(match self {
            Self::InstallWhisper => DOCTOR_FIX_WHISPER,
            Self::InstallTesseract => DOCTOR_FIX_TESSERACT,
            Self::InstallBubblewrap => DOCTOR_FIX_BUBBLEWRAP,
            Self::InstallOllama => DOCTOR_FIX_OLLAMA,
            Self::ReplaceApiKey => DOCTOR_FIX_API_KEY,
            Self::ReconnectBrowser => DOCTOR_FIX_BROWSER,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixAction {
    pub kind: FixKind,
    pub description: String,
}

impl FixAction {
    pub fn new(kind: FixKind) -> Self {
        Self {
            kind,
            description: kind.description().to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckResult {
    pub id: String,
    pub label: String,
    pub status: CheckStatus,
    pub detail: String,
    pub fix: Option<FixAction>,
}

impl CheckResult {
    pub fn passed(id: &str, label: &str, detail: String) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            status: CheckStatus::Passed,
            detail,
            fix: None,
        }
    }

    pub fn failed(id: &str, label: &str, detail: String, fix: Option<FixKind>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            status: CheckStatus::Failed,
            detail,
            fix: fix.map(FixAction::new),
        }
    }

    pub fn is_passed(&self) -> bool {
        self.status == CheckStatus::Passed
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DoctorReport {
    pub checks: Vec<CheckResult>,
}

impl DoctorReport {
    pub fn is_healthy(&self) -> bool {
        self.checks.iter().all(CheckResult::is_passed)
    }

    pub fn failures(&self) -> Vec<&CheckResult> {
        self.checks.iter().filter(|c| !c.is_passed()).collect()
    }

    pub fn find(&self, id: &str) -> Option<&CheckResult> {
        self.checks.iter().find(|c| c.id == id)
    }
}
