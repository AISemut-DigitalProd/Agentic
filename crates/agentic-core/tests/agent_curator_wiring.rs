#[path = "support/curator_fixture.rs"]
mod curator_fixture;
#[path = "support/fake_clock.rs"]
mod fake_clock;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/skill_support.rs"]
mod skill_support;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::Instant;

use agentic_core::agent::AgentRuntime;
use agentic_core::curator::ARCHIVE_DIR;
use agentic_core::memory::{MemoryStore, MemoryTarget};
use agentic_core::write_approval::SkillAuthor;
use curator_fixture::{DAY, START, curator, library, write_authored};
use fake_clock::FakeClock;
use recording_ui::RecordingUi;
use replies::text_reply;
use skill_support::{TICKS, use_call, write_skill};
use stub_ports::{PageStub, QueueLlm};
use stub_runtime::run_configured;
use tempfile::TempDir;

const AGENT_SKILL: &str = "agent-skill";
const ARCHIVE_AFTER_DAYS: u64 = 31;
const FIRST_NOTE: &str = "User suka teh";
const LATER_NOTE: &str = "User pindah ke Bandung";

#[test]
fn using_a_skill_records_usage_for_the_curator() {
    let (_dir, lib) = library();
    write_skill(&lib, "checkout", "# Checkout\nsteps\n");
    let clock = FakeClock::at(START, 0);
    let usage_reader = curator(&lib, &clock);
    let hooked = curator(&lib, &clock);
    let library = lib.clone();
    let (_rt, _ui, _llm) = run_configured(vec![use_call("checkout")], TICKS, |rt| {
        rt.with_skills(library)
            .with_curator(hooked, Arc::new(clock.clone()))
    });
    let record = &usage_reader.usage().load()["checkout"];
    assert_eq!(record.use_count, 1);
    assert_eq!(record.last_used_at, START);
}

#[test]
fn idle_tick_archives_stale_agent_made_skills_and_logs_it() {
    let (_dir, lib) = library();
    write_authored(&lib, AGENT_SKILL, SkillAuthor::AgentMade);
    let clock = FakeClock::at(START, 0);
    let curator = curator(&lib, &clock);
    curator.run_now();
    let (_sender, receiver) = channel();
    let ui = RecordingUi::default();
    let mut rt = AgentRuntime::new(PageStub, QueueLlm::default(), ui.clone(), receiver)
        .with_curator(curator, Arc::new(clock.clone()));
    let now = Instant::now();

    rt.tick(now);
    assert!(lib.dir().join(format!("{AGENT_SKILL}.md")).exists());

    clock.set(START + ARCHIVE_AFTER_DAYS * DAY);
    rt.tick(now);
    assert!(!lib.dir().join(format!("{AGENT_SKILL}.md")).exists());
    assert!(
        lib.dir()
            .join(ARCHIVE_DIR)
            .join(format!("{AGENT_SKILL}.md"))
            .exists()
    );
    assert!(ui.lines().contains(
        &"🗂 Kurator mengarsipkan 1 skill buatan agent yang lama tidak dipakai.".to_string()
    ));
}

#[test]
fn running_agent_keeps_the_curator_from_archiving() {
    let (_dir, lib) = library();
    write_authored(&lib, AGENT_SKILL, SkillAuthor::AgentMade);
    let clock = FakeClock::at(START, 0);
    let curator = curator(&lib, &clock);
    curator.run_now();
    let (_sender, receiver) = channel();
    let llm = QueueLlm::default();
    let mut rt = AgentRuntime::new(PageStub, llm.clone(), RecordingUi::default(), receiver)
        .with_curator(curator, Arc::new(clock.clone()));
    let now = Instant::now();
    clock.set(START + ARCHIVE_AFTER_DAYS * DAY);
    rt.start("", "task", now);
    rt.tick(now);
    assert!(lib.dir().join(format!("{AGENT_SKILL}.md")).exists());
}

#[test]
fn memory_prompt_block_is_snapshotted_at_run_start() {
    let dir = TempDir::new().unwrap();
    let store = MemoryStore::at(dir.path().to_path_buf());
    store.add(MemoryTarget::Memory, FIRST_NOTE).unwrap();
    let configured = store.clone();
    let (mut rt, _ui, llm) = run_configured(vec![text_reply("selesai")], 0, |rt| {
        rt.with_memory(configured)
    });
    store.add(MemoryTarget::Memory, LATER_NOTE).unwrap();
    llm.0.lock().unwrap().push_back(text_reply("lagi"));
    rt.tick(Instant::now());
    let system = rt.state.messages[0]["content"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(system.contains(FIRST_NOTE));
    assert!(!system.contains(LATER_NOTE));

    rt.start("", "tugas baru", Instant::now());
    let refreshed = rt.state.messages[0]["content"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(refreshed.contains(LATER_NOTE));
}
