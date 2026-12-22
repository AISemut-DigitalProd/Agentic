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
        match self {
            Self::InstallWhisper => "Install whisper.cpp for local transcription",
            Self::InstallTesseract => "Install tesseract for screen text recognition",
            Self::InstallBubblewrap => "Install bubblewrap for sandboxed commands",
            Self::InstallOllama => "Install Ollama for local models",
            Self::ReplaceApiKey => "Open the key settings to replace the failing key",
            Self::ReconnectBrowser => "Reconnect the browser session",
        }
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
