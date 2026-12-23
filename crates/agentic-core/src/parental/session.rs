use super::error::ParentalError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParentSession {
    expires_at: u64,
}

impl ParentSession {
    pub(super) fn new(expires_at: u64) -> Self {
        Self { expires_at }
    }

    pub fn expires_at(&self) -> u64 {
        self.expires_at
    }

    pub fn is_valid_at(&self, now: u64) -> bool {
        now < self.expires_at
    }

    pub fn ensure_valid(&self, now: u64) -> Result<(), ParentalError> {
        if self.is_valid_at(now) {
            return Ok(());
        }
        Err(ParentalError::SessionRequired)
    }
}
