use agentic_core::doctor::{FixKind, FixRunner};

pub struct GuidanceFixRunner;

fn guidance(fix: FixKind) -> &'static str {
    match fix {
        FixKind::InstallWhisper => {
            "Install whisper.cpp with your package manager or build it from source, then run doctor again"
        }
        FixKind::InstallTesseract => {
            "Install the tesseract package with your package manager, then run doctor again"
        }
        FixKind::InstallBubblewrap => {
            "Install the bubblewrap package with your package manager, then run doctor again"
        }
        FixKind::InstallOllama => {
            "Install Ollama from your package manager or its official installer, then run doctor again"
        }
        FixKind::ReplaceApiKey => {
            "Open the key settings, remove the failing key and add a working one"
        }
        FixKind::ReconnectBrowser => "Open the browser session again from the app and retry",
    }
}

impl FixRunner for GuidanceFixRunner {
    fn run(&self, fix: FixKind) -> Result<String, String> {
        Ok(guidance(fix).to_string())
    }
}
