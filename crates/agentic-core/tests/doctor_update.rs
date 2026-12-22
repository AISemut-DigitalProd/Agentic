use std::cell::Cell;

use agentic_core::update::{
    ReleaseInfo, ReleaseSource, UpdateStatus, Updater, apply_update, check_for_update,
};

struct FakeSource(Result<ReleaseInfo, String>);

impl ReleaseSource for FakeSource {
    fn latest(&self) -> Result<ReleaseInfo, String> {
        self.0.clone()
    }
}

#[derive(Default)]
struct FakeUpdater(Cell<u32>);

impl Updater for FakeUpdater {
    fn apply(&self, _release: &ReleaseInfo) -> Result<(), String> {
        self.0.set(self.0.get() + 1);
        Ok(())
    }
}

fn release(version: &str) -> FakeSource {
    FakeSource(Ok(ReleaseInfo {
        version: version.into(),
        notes: "notes".into(),
    }))
}

#[test]
fn newer_release_is_available() {
    let status = check_for_update(&release("v0.10.0"), "0.9.5").unwrap();
    assert!(matches!(status, UpdateStatus::UpdateAvailable(info) if info.version == "v0.10.0"));
}

#[test]
fn same_or_older_release_is_up_to_date() {
    assert_eq!(
        check_for_update(&release("1.2.3"), "1.2.3").unwrap(),
        UpdateStatus::UpToDate
    );
    assert_eq!(
        check_for_update(&release("1.2.2"), "1.2.3+build5").unwrap(),
        UpdateStatus::UpToDate
    );
}

#[test]
fn pre_release_is_lower_than_release() {
    let status = check_for_update(&release("1.0.0"), "1.0.0-beta.1").unwrap();
    assert!(matches!(status, UpdateStatus::UpdateAvailable(_)));
}

#[test]
fn invalid_versions_and_source_errors_surface() {
    assert!(check_for_update(&release("abc"), "1.0.0").is_err());
    assert!(check_for_update(&release("1.0.0"), "1.0").is_err());
    assert!(check_for_update(&FakeSource(Err("offline".into())), "1.0.0").is_err());
}

#[test]
fn apply_runs_only_when_update_is_available() {
    let updater = FakeUpdater::default();
    assert!(!apply_update(&updater, &UpdateStatus::UpToDate).unwrap());
    let status = check_for_update(&release("2.0.0"), "1.0.0").unwrap();
    assert!(apply_update(&updater, &status).unwrap());
    assert_eq!(updater.0.get(), 1);
}
