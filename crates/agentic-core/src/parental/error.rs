use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParentalError {
    NoPinSet,
    PinAlreadySet,
    WeakPin,
    WrongPin,
    LockedOut { until: u64 },
    SessionRequired,
    NotFound,
    Storage(String),
}

impl fmt::Display for ParentalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPinSet => write!(formatter, "No parent PIN has been set yet"),
            Self::PinAlreadySet => write!(formatter, "A parent PIN is already set"),
            Self::WeakPin => write!(formatter, "The PIN is too short"),
            Self::WrongPin => write!(formatter, "That PIN is not correct"),
            Self::LockedOut { until } => {
                write!(formatter, "Too many wrong PINs, try again after {until}")
            }
            Self::SessionRequired => write!(formatter, "A verified parent session is required"),
            Self::NotFound => write!(formatter, "Request not found"),
            Self::Storage(message) => write!(formatter, "Storage error: {message}"),
        }
    }
}

impl std::error::Error for ParentalError {}
