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

use std::fs;
use std::time::Instant;

use agentic_core::llm::ChatReply;
use replies::reply_with_call;
use serde_json::json;
use skill_support::{library, run, write_skill};
use stub_ports::tool_contents;

const SKILL: &str = "checkout";
const ORIGINAL: &str = "# Checkout\nPay safely.\n";
const REFUSAL: &str = "was left unchanged: Skill is pinned; unpin it first.";

fn approved_reply(lib: &agentic_core::skills::SkillLibrary, reply: ChatReply) -> String {
    let (mut rt, _) = run(lib, vec![reply]);
    rt.allow_pending(false, Instant::now());
    tool_contents(&rt)[0].clone()
}

#[test]
fn pinned_skills_resist_agent_rewrites() {
    let (_dir, lib) = library();
    write_skill(&lib, SKILL, ORIGINAL);
    lib.pin_skill(SKILL, true).unwrap();
    let evolve = reply_with_call(
        "evolve_skill",
        json!({"name": SKILL, "lesson": "new lesson"}),
    );
    let patch = reply_with_call(
        "patch_skill",
        json!({"name": SKILL, "target": "Pay safely.", "replacement": "Pay fast."}),
    );
    assert!(approved_reply(&lib, evolve).contains(REFUSAL));
    assert!(approved_reply(&lib, patch).contains(REFUSAL));
    assert_eq!(
        fs::read_to_string(lib.dir().join(format!("{SKILL}.md"))).unwrap(),
        ORIGINAL
    );
}
