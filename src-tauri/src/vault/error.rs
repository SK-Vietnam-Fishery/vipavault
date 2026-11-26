use thiserror::Error;

#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum VaultError {
    #[error("vault unlock failed")]
    UnlockFailed,
    #[error("password must not be empty")]
    EmptyPassword,
    #[error("display name must not be empty")]
    EmptyDisplayName,
    #[error("vault file is not a vipavault database")]
    InvalidFormat,
    #[error("profile was not found")]
    ProfileNotFound,
    #[error("vault io failed")]
    Io,
    #[error("vault database failed")]
    Database,
    #[error("key derivation failed")]
    Kdf,
}

impl VaultError {
    pub fn code(self) -> &'static str {
        match self {
            Self::UnlockFailed => "unlock_failed",
            Self::EmptyPassword => "empty_password",
            Self::EmptyDisplayName => "empty_display_name",
            Self::InvalidFormat => "invalid_format",
            Self::ProfileNotFound => "profile_not_found",
            Self::Io => "io",
            Self::Database => "database",
            Self::Kdf => "kdf",
        }
    }
}
