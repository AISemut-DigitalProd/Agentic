use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EgressError {
    HostNotAllowed { secret: String, host: String },
    SecretUnavailable { secret: String },
    InvalidUrl,
}

impl fmt::Display for EgressError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HostNotAllowed { secret, host } => {
                write!(formatter, "secret {secret} is not allowed to reach {host}")
            }
            Self::SecretUnavailable { secret } => {
                write!(formatter, "secret {secret} is unavailable")
            }
            Self::InvalidUrl => write!(formatter, "url has no host"),
        }
    }
}

impl std::error::Error for EgressError {}
