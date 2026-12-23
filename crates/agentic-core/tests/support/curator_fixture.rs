#![allow(dead_code)]

use std::fs;
use std::sync::Arc;

use agentic_core::curator::{Curator, CuratorConfig};
use agentic_core::settings::AppPaths;
use agentic_core::skills::SkillLibrary;
use agentic_core::write_approval::{SkillAuthor, tag_skill_markdown};
use tempfile::TempDir;

use super::fake_clock::FakeClock;

pub const DAY: u64 = 86_400;
pub const START: u64 = 1_000_000_000;
pub const SKILL_BODY: &str = "# Skill\nsteps\n";

pub fn library() -> (TempDir, SkillLibrary) {
    let dir = TempDir::new().unwrap();
    let paths = AppPaths::at(dir.path());
    let lib = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    (dir, lib)
}

pub fn write_authored(lib: &SkillLibrary, name: &str, author: SkillAuthor) {
    fs::create_dir_all(lib.dir()).unwrap();
    let text = tag_skill_markdown(SKILL_BODY, author);
    fs::write(lib.dir().join(format!("{name}.md")), text).unwrap();
}

pub fn curator(lib: &SkillLibrary, clock: &FakeClock) -> Curator {
    Curator::new(
        lib.clone(),
        CuratorConfig::default(),
        Arc::new(clock.clone()),
    )
}
