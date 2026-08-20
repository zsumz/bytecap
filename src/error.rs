//! Public error model for bounded I/O operations.

use std::{collections::TryReserveError, error::Error as StdError, fmt, io, string::FromUtf8Error};

/// The complete input exceeded the configured inclusive byte limit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LimitExceeded {
    max_bytes: u64,
}

impl LimitExceeded {
    pub(crate) const fn new(max_bytes: u64) -> Self {
        Self { max_bytes }
    }

    /// Returns the configured inclusive byte limit.
    pub const fn max_bytes(self) -> u64 {
        self.max_bytes
    }

    /// Returns the minimum number of bytes observed when overflow was established.
    pub fn minimum_observed_bytes(self) -> u128 {
        u128::from(self.max_bytes) + 1
    }
}

impl fmt::Display for LimitExceeded {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "input exceeds the inclusive limit of {} bytes",
            self.max_bytes
        )
    }
}

impl StdError for LimitExceeded {}

/// An error produced while enforcing a hard byte limit.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The reader produced at least one byte beyond the inclusive limit.
    LimitExceeded(LimitExceeded),
    /// The reader failed before complete bounded input could be established.
    Read(io::Error),
    /// The writer failed while copying an accepted prefix.
    Write(io::Error),
    /// The in-memory destination could not reserve the required capacity.
    Allocation(TryReserveError),
    /// Complete in-limit input was not valid UTF-8.
    InvalidUtf8(FromUtf8Error),
}

impl Error {
    /// Returns whether this error reports an exceeded byte limit.
    pub const fn is_limit_exceeded(&self) -> bool {
        matches!(self, Self::LimitExceeded(_))
    }

    /// Returns the limit error when this error reports oversized input.
    pub const fn limit_exceeded(&self) -> Option<&LimitExceeded> {
        match self {
            Self::LimitExceeded(error) => Some(error),
            Self::Read(_) | Self::Write(_) | Self::Allocation(_) | Self::InvalidUtf8(_) => None,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LimitExceeded(error) => error.fmt(formatter),
            Self::Read(error) => write!(formatter, "failed to read bounded input: {error}"),
            Self::Write(error) => write!(formatter, "failed to write bounded input: {error}"),
            Self::Allocation(error) => {
                write!(
                    formatter,
                    "failed to allocate bounded input buffer: {error}"
                )
            }
            Self::InvalidUtf8(error) => write!(formatter, "bounded input is not UTF-8: {error}"),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::LimitExceeded(error) => Some(error),
            Self::Read(error) | Self::Write(error) => Some(error),
            Self::Allocation(error) => Some(error),
            Self::InvalidUtf8(error) => Some(error),
        }
    }
}

impl From<LimitExceeded> for Error {
    fn from(error: LimitExceeded) -> Self {
        Self::LimitExceeded(error)
    }
}
