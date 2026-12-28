#[path = "support/fake_clock.rs"]
mod fake_clock;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/watch_fakes.rs"]
mod watch_fakes;
#[path = "support/watch_harness.rs"]
mod watch_harness;

use std::time::Instant;

use agentic_core::agent::{AgentRuntime, NO_WATCHES, WATCH_UNAVAILABLE};
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use std::sync::mpsc::channel;
use stub_ports::{PageStub, QueueLlm, tool_contents};
use watch_harness::*;

#[test]
fn watch_page_adds_lists_and_stops() {
    let mut s = setup();
    s.llm.0.lock().unwrap().extend([
        reply_with_call("watch_page", json!({"op": "list"})),
        reply_with_call(
            "watch_page",
            json!({
                "url": "https://shop.test/item",
                "selector": ".price",
                "condition": "harga di bawah 500000",
                "interval_secs": 120
            }),
        ),
        reply_with_call("watch_page", json!({"op": "list"})),
        reply_with_call("watch_page", json!({"op": "stop", "id": "job-1"})),
        reply_with_call(
            "watch_page",
            json!({"url": "https://shop.test/item", "selector": ".price", "condition": "terserah"}),
        ),
        text_reply("selesai"),
    ]);
    let start = Instant::now();
    s.rt.start("SYS", "pantau", start);
    drive(&mut s.rt, start);
    let contents = tool_contents(&s.rt);
    assert_eq!(contents[0], NO_WATCHES);
    assert!(contents[1].starts_with("Watch job-1 created: https://shop.test/item every 120s"));
    assert!(contents[2].starts_with("[job-1] https://shop.test/item"));
    assert_eq!(contents[3], "Watch job-1 stopped.");
    assert!(contents[4].starts_with("Failed to create watch:"));
}

#[test]
fn due_watch_job_runs_check_and_notifies_without_starting_a_run() {
    let mut s = setup();
    s.llm.0.lock().unwrap().extend([
        reply_with_call(
            "watch_page",
            json!({
                "url": "https://shop.test/item",
                "selector": ".price",
                "condition": "harga di bawah 500000",
                "interval_secs": 60
            }),
        ),
        reply_with_call("done", json!({"summary": "ok"})),
        reply_with_call("done", json!({"summary": "ok"})),
    ]);
    let start = Instant::now();
    s.rt.start("SYS", "pantau", start);
    drive(&mut s.rt, start);
    assert!(!s.rt.state.running);

    s.clock.set(START + DUE_AFTER_SECS);
    wait_for_check_log(&mut s, start, "dicek");
    assert!(!s.rt.state.running);
    assert_eq!(s.notifier.sent.lock().unwrap().len(), 1);
    let sent = s.notifier.sent.lock().unwrap()[0].clone();
    assert_eq!(sent.0, "Pantauan halaman terpenuhi");
    assert!(sent.1.contains("Rp 499.000"));
    assert!(
        s.ui.lines()
            .iter()
            .any(|l| l.contains("Pantauan [job-1] dicek: Rp 499.000"))
    );
}

#[test]
fn failed_check_is_logged_and_never_notifies() {
    let mut s = setup();
    s.light.set(Err("koneksi putus".to_string()));
    add_price_watch(&mut s);
    s.clock.set(START + DUE_AFTER_SECS);
    wait_for_check_log(&mut s, Instant::now(), "gagal dicek");
    assert!(s.notifier.sent.lock().unwrap().is_empty());
}

#[test]
fn due_check_does_not_block_the_tick() {
    let mut s = setup();
    s.light.delay(CHECK_DELAY);
    add_price_watch(&mut s);
    s.clock.set(START + DUE_AFTER_SECS);
    let began = Instant::now();
    s.rt.tick(began + STEP * TICKS);
    assert!(began.elapsed() < CHECK_DELAY);
    assert!(s.notifier.sent.lock().unwrap().is_empty());
    wait_for_check_log(&mut s, began, "dicek");
    assert_eq!(s.notifier.sent.lock().unwrap().len(), 1);
}

#[test]
fn watch_page_without_a_service_reports_it_is_unavailable() {
    let (ui, llm) = (RecordingUi::default(), QueueLlm::default());
    llm.0.lock().unwrap().extend([
        reply_with_call("watch_page", json!({"op": "list"})),
        text_reply("ok"),
    ]);
    let (_sender, receiver) = channel();
    let mut rt = AgentRuntime::new(PageStub, llm, ui, receiver);
    let start = Instant::now();
    rt.start("SYS", "pantau", start);
    drive(&mut rt, start);
    assert_eq!(tool_contents(&rt)[0], WATCH_UNAVAILABLE);
}
