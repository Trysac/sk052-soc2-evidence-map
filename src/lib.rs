// The README is the crate documentation, so its usage example runs as a doc test.
#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

pub mod cli;
pub mod data;
pub mod date;
pub mod render;
pub mod scan;

use std::fmt;

const MAX_MESSAGE_CHARS: usize = 200;

/// Every failure of the library; each variant has a stable machine-readable code.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Bad command line.
    Usage(String),
    /// The path to scan is not a directory.
    NotADirectory,
    /// A file could not be read.
    Io,
    /// A date is not a valid `YYYY-MM-DD` date.
    InvalidDate,
    /// The criteria data or the scope file is malformed.
    InvalidData(String),
    /// An input exceeded a size, depth or count limit.
    LimitExceeded,
}

fn truncate(message: &str) -> String {
    message.chars().take(MAX_MESSAGE_CHARS).collect()
}

impl Error {
    /// Builds a usage error; the message is cut to 200 characters.
    #[must_use]
    pub fn usage(message: &str) -> Self {
        Self::Usage(truncate(message))
    }

    /// Builds an invalid-data error; the message is cut to 200 characters.
    #[must_use]
    pub fn invalid(message: &str) -> Self {
        Self::InvalidData(truncate(message))
    }

    /// The stable machine-readable code of the error.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Usage(_) => "usage",
            Self::NotADirectory => "not_a_directory",
            Self::Io => "io",
            Self::InvalidDate => "invalid_date",
            Self::InvalidData(_) => "invalid_data",
            Self::LimitExceeded => "limit_exceeded",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(m) => write!(f, "usage error: {m}"),
            Self::NotADirectory => f.write_str("path is not a directory"),
            Self::Io => f.write_str("a file could not be read"),
            Self::InvalidDate => f.write_str("date must be a valid YYYY-MM-DD"),
            Self::InvalidData(m) => write!(f, "invalid data: {m}"),
            Self::LimitExceeded => f.write_str("a size, depth or count limit was exceeded"),
        }
    }
}

impl std::error::Error for Error {}
