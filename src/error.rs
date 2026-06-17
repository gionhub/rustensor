use std::fmt;

pub type Result<T> = std::result::Result<T, RustensorError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RustensorError {
    InvalidMagic,
    InvalidHeader,
    UnsupportedVersion { found: u16, supported: u16 },
    InvalidFlags { found: u16 },
    PayloadTooLarge { found: u64, max: u64 },
    IoError(String),
}

impl fmt::Display for RustensorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMagic => write!(f, "invalid RTEN magic bytes"),
            Self::InvalidHeader => write!(f, "invalid RTEN header"),
            Self::UnsupportedVersion { found, supported } => write!(
                f,
                "unsupported RTEN format version: found {found}, supported {supported}"
            ),
            Self::InvalidFlags { found } => {
                write!(f, "invalid RTEN flags: found {found}")
            }
            Self::PayloadTooLarge { found, max } => write!(
                f,
                "RTEN payload too large: found {found} bytes, max {max} bytes"
            ),
            Self::IoError(message) => write!(f, "I/O error: {message}"),
        }
    }
}

impl std::error::Error for RustensorError {}

impl From<std::io::Error> for RustensorError {
    fn from(value: std::io::Error) -> Self {
        Self::IoError(value.to_string())
    }
}
