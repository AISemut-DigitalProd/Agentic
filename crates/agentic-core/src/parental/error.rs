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

impl ParentalError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::NoPinSet => "no_pin",
            Self::PinAlreadySet => "pin_exists",
            Self::WeakPin => "weak_pin",
            Self::WrongPin => "wrong_pin",
            Self::LockedOut { .. } => "locked_out",
            Self::SessionRequired => "session_required",
            Self::NotFound => "not_found",
            Self::Storage(_) => "storage",
        }
    }
}

impl fmt::Display for ParentalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPinSet => write!(formatter, "PIN orang tua belum dibuat"),
            Self::PinAlreadySet => write!(formatter, "PIN orang tua sudah dibuat"),
            Self::WeakPin => write!(formatter, "PIN terlalu pendek"),
            Self::WrongPin => write!(formatter, "PIN salah"),
            Self::LockedOut { until } => {
                write!(
                    formatter,
                    "PIN salah terlalu sering, coba lagi setelah {until}"
                )
            }
            Self::SessionRequired => write!(formatter, "Buka kunci dengan PIN orang tua dulu"),
            Self::NotFound => write!(formatter, "Permintaan tidak ditemukan"),
            Self::Storage(message) => write!(formatter, "Gagal menyimpan: {message}"),
        }
    }
}

impl std::error::Error for ParentalError {}
