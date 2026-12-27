use super::check::{CheckResult, FixKind};
use super::ports::CommandProbe;
use crate::ui_text::{DOCTOR_NOT_ON_PATH, render};

pub const WHISPER_PROGRAMS: [&str; 2] = ["whisper-cli", "whisper-cpp"];
pub const TESSERACT_PROGRAM: &str = "tesseract";
pub const BWRAP_PROGRAM: &str = "bwrap";
pub const OLLAMA_PROGRAM: &str = "ollama";

struct Dependency {
    id: &'static str,
    label: &'static str,
    programs: &'static [&'static str],
    fix: FixKind,
}

const DEPENDENCIES: [Dependency; 4] = [
    Dependency {
        id: "whisper",
        label: "whisper.cpp",
        programs: &WHISPER_PROGRAMS,
        fix: FixKind::InstallWhisper,
    },
    Dependency {
        id: "tesseract",
        label: "tesseract",
        programs: &[TESSERACT_PROGRAM],
        fix: FixKind::InstallTesseract,
    },
    Dependency {
        id: "bwrap",
        label: "bubblewrap",
        programs: &[BWRAP_PROGRAM],
        fix: FixKind::InstallBubblewrap,
    },
    Dependency {
        id: "ollama",
        label: "Ollama",
        programs: &[OLLAMA_PROGRAM],
        fix: FixKind::InstallOllama,
    },
];

pub fn check_dependencies(probe: &dyn CommandProbe) -> Vec<CheckResult> {
    DEPENDENCIES
        .iter()
        .map(|dependency| check_one(probe, dependency))
        .collect()
}

fn check_one(probe: &dyn CommandProbe, dependency: &Dependency) -> CheckResult {
    let found = dependency
        .programs
        .iter()
        .find_map(|program| probe.locate(program).map(|path| (*program, path)));
    let Some((program, path)) = found else {
        return CheckResult::failed(
            dependency.id,
            dependency.label,
            render(DOCTOR_NOT_ON_PATH, &[("program", dependency.label)]),
            Some(dependency.fix),
        );
    };
    let detail = match probe.version(program) {
        Some(version) => format!("{path} ({version})"),
        None => path,
    };
    CheckResult::passed(dependency.id, dependency.label, detail)
}
