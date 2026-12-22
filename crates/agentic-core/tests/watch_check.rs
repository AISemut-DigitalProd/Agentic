#[path = "support/fake_clock.rs"]
mod fake_clock;
#[path = "support/watch_check_fakes.rs"]
mod watch_check_fakes;
#[path = "support/watch_fakes.rs"]
mod watch_fakes;

use std::sync::Arc;

use agentic_core::scheduler::Scheduler;
use agentic_core::watch::{
    CheckSource, INTERVAL_TOO_SHORT, MAX_ACTIVE_WATCHES, MIN_WATCH_INTERVAL_SECS, MISSING_TARGET,
    NO_BROWSER_FALLBACK, TOO_MANY_WATCHES, WatchChecker, WatchRequest, WatchService, WatchStore,
    is_watch_job,
};
use fake_clock::FakeClock;
use tempfile::TempDir;
use watch_check_fakes::{FakeBrowser, set_page};
use watch_fakes::{FakeLight, FakeNotifier};

const START: u64 = 1_000;
const INTERVAL: u64 = 60;
const PRICE_PAGE: &str = r#"<html><body><span class="price">Rp 550.000</span></body></html>"#;
const CHEAP_PAGE: &str = r#"<html><body><span class="price">Rp 499.000</span></body></html>"#;
const SHELL_PAGE: &str = "<html><body><noscript>Please enable JavaScript</noscript></body></html>";

struct Fixture {
    _dir: TempDir,
    clock: FakeClock,
    scheduler: Scheduler,
    service: WatchService,
    notifier: FakeNotifier,
}

fn fixture(light: &FakeLight, browser: Option<FakeBrowser>) -> Fixture {
    let dir = TempDir::new().unwrap();
    let clock = FakeClock::at(START, 0);
    let scheduler = Scheduler::new(dir.path().join("jobs.json"), Arc::new(clock.clone()));
    let store = WatchStore::new(dir.path().join("watches.json"));
    let browser = browser.map(|b| Arc::new(b) as Arc<dyn agentic_core::watch::BrowserCheckPort>);
    let checker = WatchChecker::new(Arc::new(light.clone()), browser);
    let notifier = FakeNotifier::default();
    let service = WatchService::new(
        scheduler.clone(),
        store,
        checker,
        Arc::new(notifier.clone()),
    );
    Fixture {
        _dir: dir,
        clock,
        scheduler,
        service,
        notifier,
    }
}

fn request(condition: &str) -> WatchRequest {
    WatchRequest {
        url: "https://shop.test/item".into(),
        selector: Some(".price".into()),
        mark: None,
        condition: condition.into(),
        interval_secs: INTERVAL,
    }
}

fn due_job(fx: &Fixture) -> agentic_core::scheduler::ScheduledJob {
    fx.clock
        .set(fx.clock.now.load(std::sync::atomic::Ordering::SeqCst) + INTERVAL + 1);
    fx.scheduler.pop_due().expect("job due")
}

#[test]
fn light_fetch_triggers_when_price_drops_below_threshold() {
    let light = FakeLight::page(PRICE_PAGE);
    let fx = fixture(&light, None);
    let spec = fx.service.create(request("harga di bawah 500000")).unwrap();
    let job = due_job(&fx);
    assert!(is_watch_job(&job));
    assert_eq!(job.id, spec.id);

    let first = fx.service.run_due(&job).unwrap();
    assert!(!first.triggered);
    assert_eq!(first.source, CheckSource::Light);
    assert!(fx.notifier.sent.lock().unwrap().is_empty());

    set_page(&light, CHEAP_PAGE);
    let job = due_job(&fx);
    let second = fx.service.run_due(&job).unwrap();
    assert!(second.triggered);
    let sent = fx.notifier.sent.lock().unwrap();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].1.contains("499.000"));
}

#[test]
fn text_change_needs_a_previous_value() {
    let light = FakeLight::page(PRICE_PAGE);
    let fx = fixture(&light, None);
    fx.service.create(request("teks berubah")).unwrap();

    let first = fx.service.run_due(&due_job(&fx)).unwrap();
    assert!(!first.triggered);
    let same = fx.service.run_due(&due_job(&fx)).unwrap();
    assert!(!same.triggered);
    set_page(&light, CHEAP_PAGE);
    let changed = fx.service.run_due(&due_job(&fx)).unwrap();
    assert!(changed.triggered);
    assert_eq!(fx.notifier.sent.lock().unwrap().len(), 1);
}

#[test]
fn blocked_page_falls_back_to_browser() {
    let light = FakeLight::page(SHELL_PAGE);
    let browser = FakeBrowser::returning("Rp 450.000");
    let calls = browser.calls.clone();
    let fx = fixture(&light, Some(browser));
    fx.service.create(request("price below 500000")).unwrap();

    let result = fx.service.run_due(&due_job(&fx)).unwrap();
    assert_eq!(result.source, CheckSource::Browser);
    assert!(result.triggered);
    assert_eq!(calls.lock().unwrap().as_slice(), [".price".to_string()]);
}

#[test]
fn missing_selector_and_failed_fetch_fall_back_to_browser() {
    let light = FakeLight::page("<html><body><p>nothing</p></body></html>");
    let fx = fixture(&light, Some(FakeBrowser::returning("Rp 450.000")));
    fx.service.create(request("price below 500000")).unwrap();
    let result = fx.service.run_due(&due_job(&fx)).unwrap();
    assert_eq!(result.source, CheckSource::Browser);

    *light.body.lock().unwrap() = Err("offline".into());
    let result = fx.service.run_due(&due_job(&fx)).unwrap();
    assert_eq!(result.source, CheckSource::Browser);
}

#[test]
fn blocked_page_without_browser_reports_error() {
    let light = FakeLight::page(SHELL_PAGE);
    let fx = fixture(&light, None);
    fx.service.create(request("teks berubah")).unwrap();
    let error = fx.service.run_due(&due_job(&fx)).unwrap_err();
    assert_eq!(error, NO_BROWSER_FALLBACK);
}

#[test]
fn mark_target_uses_mark_selector() {
    let light = FakeLight::page(SHELL_PAGE);
    let browser = FakeBrowser::returning("Rp 450.000");
    let calls = browser.calls.clone();
    let fx = fixture(&light, Some(browser));
    let mut req = request("price below 500000");
    req.selector = None;
    req.mark = Some(7);
    fx.service.create(req).unwrap();
    fx.service.run_due(&due_job(&fx)).unwrap();
    assert!(calls.lock().unwrap()[0].contains("\"7\""));
}

#[test]
fn limits_are_enforced_with_clear_errors() {
    let light = FakeLight::page(PRICE_PAGE);
    let fx = fixture(&light, None);

    let mut fast = request("teks berubah");
    fast.interval_secs = MIN_WATCH_INTERVAL_SECS - 1;
    assert_eq!(fx.service.create(fast).unwrap_err(), INTERVAL_TOO_SHORT);

    let mut no_target = request("teks berubah");
    no_target.selector = None;
    assert_eq!(fx.service.create(no_target).unwrap_err(), MISSING_TARGET);

    for _ in 0..MAX_ACTIVE_WATCHES {
        fx.service.create(request("teks berubah")).unwrap();
    }
    assert_eq!(
        fx.service.create(request("teks berubah")).unwrap_err(),
        TOO_MANY_WATCHES
    );
    assert_eq!(fx.scheduler.list().len(), MAX_ACTIVE_WATCHES);
}

#[test]
fn stop_removes_watch_and_job() {
    let light = FakeLight::page(PRICE_PAGE);
    let fx = fixture(&light, None);
    let spec = fx.service.create(request("teks berubah")).unwrap();
    assert_eq!(fx.service.list().len(), 1);
    fx.service.stop(&spec.id).unwrap();
    assert!(fx.service.list().is_empty());
    assert!(fx.scheduler.list().is_empty());
    assert!(fx.service.stop(&spec.id).is_err());
}
