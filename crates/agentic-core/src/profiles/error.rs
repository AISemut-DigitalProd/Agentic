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
            Self::InvalidId => write!(
                formatter,
                "ID profil hanya boleh huruf kecil a-z, angka 0-9, - dan _"
            ),
            Self::InvalidName => write!(formatter, "Profil perlu nama tampilan"),
            Self::Duplicate => write!(formatter, "Profil dengan ID itu sudah ada"),
            Self::NotFound => write!(formatter, "Profil tidak ditemukan"),
            Self::ParentRequired => {
                write!(formatter, "Perlu sesi orang tua yang sudah diverifikasi")
            }
            Self::ActiveProfile => write!(formatter, "Profil yang sedang aktif tidak bisa dihapus"),
            Self::LastProfile => write!(formatter, "Profil terakhir tidak bisa dihapus"),
            Self::Parental(error) => write!(formatter, "{error}"),
            Self::Storage(message) => write!(formatter, "Gagal menyimpan: {message}"),
        }
    }
}

impl std::error::Error for ProfileError {}

impl From<ParentalError> for ProfileError {
    fn from(error: ParentalError) -> Self {
        Self::Parental(error)
    }
}
