#![allow(dead_code)]

use std::fs;

use agentic_core::llm::ChatReply;
use agentic_core::settings::AppPaths;
use agentic_core::skills::SkillLibrary;
use serde_json::json;
use tempfile::TempDir;

use super::recording_ui::RecordingUi;
use super::replies::reply_with_call;
use super::stub_ports::Runtime;
use super::stub_runtime::run_configured;

pub const TICKS: usize = 12;

pub fn library() -> (TempDir, SkillLibrary) {
    let dir = TempDir::new().unwrap();
    let paths = AppPaths::at(dir.path());
    let lib = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    (dir, lib)
}

pub fn write_skill(lib: &SkillLibrary, name: &str, body: &str) {
    fs::create_dir_all(lib.dir()).unwrap();
    fs::write(lib.dir().join(format!("{name}.md")), body).unwrap();
}

pub fn run(lib: &SkillLibrary, replies: Vec<ChatReply>) -> (Runtime, RecordingUi) {
    let lib = lib.clone();
    let (rt, ui, _) = run_configured(replies, TICKS, |rt| rt.with_skills(lib));
    (rt, ui)
}

pub fn use_call(name: &str) -> ChatReply {
    reply_with_call("use_skill", json!({"name": name}))
}
