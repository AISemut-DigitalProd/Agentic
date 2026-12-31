#[path = "support/fake_clock.rs"]
mod fake_clock;
#[path = "support/parental_fixture.rs"]
mod parental_fixture;

use agentic_core::parental::ParentalError;
use parental_fixture::{PIN, child_service};

const NEW_PIN: &str = "9153";
const SHORT_PIN: &str = "1";
const EXTRA_MINUTES: u32 = 15;
const SECOND_GRANT_MINUTES: u32 = 10;

#[test]
fn managing_requires_an_unlocked_parent_session() {
    let fixture = child_service();
    assert_eq!(
        fixture.service.change_pin(NEW_PIN),
        Err(ParentalError::SessionRequired)
    );
    assert_eq!(
        fixture.service.grant_extra_time(EXTRA_MINUTES),
        Err(ParentalError::SessionRequired)
    );
}

#[test]
fn change_pin_replaces_the_unlock_pin() {
    let fixture = child_service();
    fixture.service.unlock(PIN).unwrap();
    assert_eq!(
        fixture.service.change_pin(SHORT_PIN),
        Err(ParentalError::WeakPin)
    );
    fixture.service.change_pin(NEW_PIN).unwrap();
    fixture.service.lock().unwrap();
    assert_eq!(fixture.service.unlock(PIN), Err(ParentalError::WrongPin));
    fixture.service.unlock(NEW_PIN).unwrap();
}

#[test]
fn extra_time_accumulates_in_the_status() {
    let fixture = child_service();
    fixture.service.unlock(PIN).unwrap();
    fixture.service.grant_extra_time(EXTRA_MINUTES).unwrap();
    fixture
        .service
        .grant_extra_time(SECOND_GRANT_MINUTES)
        .unwrap();
    assert_eq!(
        fixture.service.status_json()["extraMinutes"],
        EXTRA_MINUTES + SECOND_GRANT_MINUTES
    );
}
