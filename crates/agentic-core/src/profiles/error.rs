use std::fmt;

use crate::parental::ParentalError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileError {
    InvalidId,
    InvalidName,
    Duplicate,
    NotFound,
    ParentRequired,
    ActiveProfile,
    LastProfile,
    Parental(ParentalError),
    Storage(String),
}

impl fmt::Display for ProfileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidId => write!(formatter, "Profile ids use only a-z, 0-9, - and _"),
            Self::InvalidName => write!(formatter, "A profile needs a display name"),
            Self::Duplicate => write!(formatter, "A profile with that id already exists"),
            Self::NotFound => write!(formatter, "Profile not found"),
            Self::ParentRequired => write!(formatter, "A verified parent session is required"),
            Self::ActiveProfile => write!(formatter, "The active profile cannot be deleted"),
            Self::LastProfile => write!(formatter, "The last profile cannot be deleted"),
            Self::Parental(error) => write!(formatter, "{error}"),
            Self::Storage(message) => write!(formatter, "Storage error: {message}"),
        }
    }
}

impl std::error::Error for ProfileError {}

impl From<ParentalError> for ProfileError {
    fn from(error: ParentalError) -> Self {
        Self::Parental(error)
    }
}
