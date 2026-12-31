use super::error::ParentalError;
use super::service::ParentalService;

const AREA_CHANGE_PIN: &str = "change_pin";
const AREA_EXTRA_TIME: &str = "extra_time";

impl ParentalService {
    pub fn change_pin(&self, new_pin: &str) -> Result<(), ParentalError> {
        let session = self.valid_session()?;
        let _guard = self.exclusive();
        let result = self.profiles.change_pin(&session, self.now(), new_pin);
        self.record_outcome(AREA_CHANGE_PIN, result.is_ok());
        result
    }

    pub fn grant_extra_time(&self, minutes: u32) -> Result<(), ParentalError> {
        let session = self.valid_session()?;
        let _guard = self.exclusive();
        let result = self.ledger.grant_extra_time(&session, self.time(), minutes);
        self.record_outcome(AREA_EXTRA_TIME, result.is_ok());
        result
    }
}
