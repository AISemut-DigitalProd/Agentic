#[path = "support/fake_clock.rs"]
mod fake_clock;
#[path = "support/parental_fixture.rs"]
mod parental_fixture;

use agentic_core::approval::{AuditLog, ConsentRequest, Risk};
use agentic_core::parental::{NavigationVerdict, SECS_PER_DAY};
use parental_fixture::{NOW, PIN, child_service, unlock_and_patch};
use serde_json::json;

const HOUR: u64 = 3600;
const BLOCKED_URL: &str = "https://www.roblox.com/games";
const AUDIT_TAIL: usize = 20;
const QUOTA_TICKS: u64 = 20;
const TICK_STEP_SECS: u64 = 4;
const BEDTIME_START_MINUTE: u32 = 600;
const BEDTIME_END_MINUTE: u32 = 660;

fn purchase() -> ConsentRequest {
    ConsentRequest {
        risk: Risk::External,
        tool: "purchase_item".into(),
        host: "shop.example".into(),
    }
}

#[test]
fn sensitive_actions_wait_for_the_parent_and_reads_pass() {
    let fixture = child_service();
    let note = fixture.service.gate_request(&purchase()).unwrap();
    assert!(note.contains("orang tua"));
    let read = ConsentRequest {
        risk: Risk::Read,
        tool: "browser.read_page".into(),
        host: "kids.example".into(),
    };
    assert!(fixture.service.gate_request(&read).is_none());
    let click = ConsentRequest {
        risk: Risk::Write,
        tool: "browser.click".into(),
        host: "kids.example".into(),
    };
    assert!(fixture.service.gate_request(&click).is_none());
    fixture.service.unlock(PIN).unwrap();
    let pending = fixture.service.queue().unwrap();
    assert_eq!(pending.len(), 1);
    fixture.service.decide(pending[0].request.id, true).unwrap();
    fixture.service.lock().unwrap();
    assert!(fixture.service.gate_request(&purchase()).is_none());
    assert!(fixture.service.gate_request(&purchase()).is_some());
}

#[test]
fn bedtime_blocks_prompts_tools_and_navigation() {
    let fixture = child_service();
    let bedtime = json!({"limits": {"bedtime": {
        "start_minute": BEDTIME_START_MINUTE,
        "end_minute": BEDTIME_END_MINUTE
    }}});
    unlock_and_patch(&fixture, bedtime);
    let message = fixture.service.check_prompt("halo").unwrap_err();
    assert!(message.contains("tidur"));
    let click = json!({"action": "click"});
    assert!(fixture.service.check_tool("click", &click).is_err());
    assert!(matches!(
        fixture.service.check_navigation("https://kids.example/"),
        NavigationVerdict::Deny { .. }
    ));
    fixture.clock.set(NOW + 2 * HOUR);
    assert!(fixture.service.check_prompt("halo").is_ok());
}

#[test]
fn usage_ticks_accumulate_and_announce_the_quota_lock_once() {
    let fixture = child_service();
    unlock_and_patch(&fixture, json!({"limits": {"daily_minutes": 1}}));
    assert!(fixture.service.usage_tick().is_none());
    let mut announcements = Vec::new();
    for step in 1..=QUOTA_TICKS {
        fixture.clock.set(NOW + step * TICK_STEP_SECS);
        announcements.extend(fixture.service.usage_tick());
    }
    assert_eq!(announcements.len(), 1);
    assert!(announcements[0].contains("Waktu layar"));
    assert!(fixture.service.check_prompt("halo").is_err());
}

#[test]
fn study_mode_changes_the_child_system_prompt() {
    let fixture = child_service();
    let plain = fixture.service.child_system_prompt().unwrap();
    assert!(!plain.contains("Study mode"));
    unlock_and_patch(&fixture, json!({"study_mode": true}));
    let study = fixture.service.child_system_prompt().unwrap();
    assert!(study.contains("Study mode"));
}

#[test]
fn daily_report_is_built_once_per_day_and_stored() {
    let fixture = child_service();
    fixture.service.check_prompt("kenapa ada pelangi").unwrap();
    assert!(fixture.service.due_report().is_none());
    fixture.clock.set(NOW + 11 * HOUR);
    let report = fixture.service.due_report().unwrap();
    assert_eq!(report.questions, ["kenapa ada pelangi"]);
    assert!(fixture.service.stored_report_path(report.day).exists());
    assert!(fixture.service.due_report().is_none());
    fixture.clock.set(NOW + SECS_PER_DAY + 11 * HOUR);
    assert!(fixture.service.due_report().is_some());
}

#[test]
fn parental_decisions_and_blocks_reach_the_audit_log() {
    let fixture = child_service();
    fixture.service.check_navigation(BLOCKED_URL);
    fixture.service.unlock(PIN).unwrap();
    let tools: Vec<String> = AuditLog::at(fixture.paths.audit_file())
        .tail(AUDIT_TAIL)
        .iter()
        .filter_map(|row| row["tool"].as_str().map(str::to_string))
        .collect();
    assert!(tools.contains(&"parental.navigation".to_string()));
    assert!(tools.contains(&"parental.unlock".to_string()));
    assert!(tools.contains(&"parental.lock".to_string()));
}
